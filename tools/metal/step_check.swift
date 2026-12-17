// step_check: one row step of the DD on the GPU against `step_oracle.txt` (made by `STEP_ORACLE=... cargo test
// step_oracle` from sweep_state on (2,2,2,2)). Signs come from the emitted `dot_sign` (one thread per live ray),
// fresh rays from the emitted `pair_if_adjacent` (one thread per positive×negative pair); carried rays, the
// mask union on duplicates and the dedupe are the host's. Prints STEP_OK when the (ray, mask) sets agree.
// Run: swiftc -O step_check.swift -o step_check && ./step_check <maph-binary> [oracle-dir]
import Foundation
import Metal
let maph = CommandLine.arguments.count > 1 ? CommandLine.arguments[1] : "maph"
let dir = CommandLine.arguments.count > 2 ? CommandLine.arguments[2] : "tools/metal"
func emit(_ node: String) -> String {
    let p = Process(); p.executableURL = URL(fileURLWithPath: maph); p.arguments = ["metal", "--node", node]
    let pipe = Pipe(); p.standardOutput = pipe; try! p.run()
    let t = String(data: pipe.fileHandleForReading.readDataToEndOfFile(), encoding: .utf8)!; p.waitUntilExit(); return t
}
let device = MTLCreateSystemDefaultDevice()!
let q = device.makeCommandQueue()!
func library(_ node: String, _ wrappers: String) -> MTLLibrary {
    do { return try device.makeLibrary(source: "#include <metal_stdlib>\nusing namespace metal;\n" + emit(node) + wrappers, options: nil) }
    catch { print("LIB ERROR (\(node)):", error); exit(2) }
}
let DIM = 49, LOG = 6, WORDS = 4

// --- oracle ---
let lines = try String(contentsOfFile: dir + "/step_oracle.txt", encoding: .utf8).split(separator: "\n")
var row: [Int64] = [], minShared = 0, rowIndex = 0, live0 = 0, live1 = 0
var before: [([Int64], [UInt64])] = [], after: [([Int64], [UInt64])] = []
var section = ""
for line in lines {
    let f = line.split(separator: " ")
    switch f[0] {
    case "dim": break
    case "row_index": rowIndex = Int(f[1])!
    case "min_shared": minShared = Int(f[1])!
    case "row": row = f.dropFirst().map { Int64($0)! }
    case "before": section = "before"; live0 = Int(f[1])!
    case "after": section = "after"; live1 = Int(f[1])!
    case "ray":
        let parts = line.split(separator: "|")
        let ray = parts[0].split(separator: " ").dropFirst().map { Int64($0)! }
        let mask = parts[1].split(separator: " ").map { UInt64($0)! }
        if section == "before" { before.append((ray, mask)) } else { after.append((ray, mask)) }
    default: break
    }
}
precondition(before.count == live0 && after.count == live1)
func lo(_ v: Int64) -> UInt64 { UInt64(bitPattern: v) }
func hi(_ v: Int64) -> UInt64 { v < 0 ? UInt64.max : 0 }
func buf(_ a: [UInt64]) -> MTLBuffer { device.makeBuffer(bytes: a, length: max(a.count, 1) * 8, options: .storageModeShared)! }
func dispatch(_ pso: MTLComputePipelineState, _ buffers: [MTLBuffer], _ threads: Int) {
    let cb = q.makeCommandBuffer()!; let enc = cb.makeComputeCommandEncoder()!
    enc.setComputePipelineState(pso)
    for (i, b) in buffers.enumerated() { enc.setBuffer(b, offset: 0, index: i) }
    enc.dispatchThreads(MTLSize(width: threads, height: 1, depth: 1), threadsPerThreadgroup: MTLSize(width: 64, height: 1, depth: 1))
    enc.endEncoding(); cb.commit(); cb.waitUntilCompleted()
    if let e = cb.error { print("kernel error:", e); exit(1) }
}

// --- signs (lib A: dot_sign) ---
let libA = library("dot_sign", """

kernel void sk(device const ulong* row_lo [[buffer(0)]], device const ulong* row_hi [[buffer(1)]],
               device const ulong* rays_lo [[buffer(2)]], device const ulong* rays_hi [[buffer(3)]],
               device int* out [[buffer(4)]], uint t [[thread_position_in_grid]]) {
    ulong rl[49]; ulong rh[49]; ulong xl[49]; ulong xh[49];
    for (uint i = 0; i < 49; i++) { rl[i] = row_lo[i]; rh[i] = row_hi[i]; xl[i] = rays_lo[t * 49 + i]; xh[i] = rays_hi[t * 49 + i]; }
    out[t] = dot_sign(rl, rh, xl, xh);
}
""")
let psoSign = try device.makeComputePipelineState(function: libA.makeFunction(name: "sk")!)
let signsOut = device.makeBuffer(length: live0 * 4, options: .storageModeShared)!
dispatch(psoSign, [buf(row.map(lo)), buf(row.map(hi)), buf(before.flatMap { $0.0.map(lo) }), buf(before.flatMap { $0.0.map(hi) }), signsOut], live0)
let signs = signsOut.contents().bindMemory(to: Int32.self, capacity: live0)
var positive: [Int] = [], negative: [Int] = [], zero: [Int] = []
for t in 0..<live0 {
    if signs[t] > 0 { positive.append(t) } else if signs[t] < 0 { negative.append(t) } else { zero.append(t) }
}

// --- fresh rays (lib B: pair_if_adjacent) ---
let libB = library("pair_if_adjacent", """

kernel void pk(device const ulong* row_lo [[buffer(0)]], device const ulong* row_hi [[buffer(1)]],
               device const ulong* flat_lo [[buffer(2)]], device const ulong* flat_hi [[buffer(3)]],
               device const ulong* masks [[buffer(4)]], device const ulong* pairs [[buffer(5)]],
               device int* verdict [[buffer(6)]], device ulong* out_lo [[buffer(7)]], device ulong* out_hi [[buffer(8)]],
               device const ulong* params [[buffer(9)]], uint t [[thread_position_in_grid]]) {
    ulong live = params[0]; ulong min_shared = params[1];
    ulong rl[49]; ulong rh[49]; ulong fl[8192]; ulong fh[8192]; ulong mk[1024]; ulong ol[49]; ulong oh[49];
    for (uint i = 0; i < 49; i++) { rl[i] = row_lo[i]; rh[i] = row_hi[i]; }
    for (ulong i = 0; i < 8ul * 64ul; i++) { fl[i] = flat_lo[i]; fh[i] = flat_hi[i]; }
    for (ulong i = 0; i < live * 4ul; i++) { mk[i] = masks[i]; }
    ulong p = pairs[t * 2]; ulong qq = pairs[t * 2 + 1];
    int v = pair_if_adjacent(rl, rh, fl, fh, mk, live, p, qq, min_shared, ol, oh);
    verdict[t] = v;
    if (v != 0) { for (uint i = 0; i < 49; i++) { out_lo[t * 49 + i] = ol[i]; out_hi[t * 49 + i] = oh[i]; } }
}
""")
let psoPair = try device.makeComputePipelineState(function: libB.makeFunction(name: "pk")!)
// beano-flat rays: slot j at (j << LOG) | i
var flatLo = [UInt64](repeating: 0, count: 128 * 64), flatHi = flatLo
for t in 0..<live0 {
    for i in 0..<DIM {
        flatLo[(t << LOG) | i] = lo(before[t].0[i]); flatHi[(t << LOG) | i] = hi(before[t].0[i])
    }
}
var masksFlat: [UInt64] = []
for b in before { masksFlat += b.1 }
var pairsFlat: [UInt64] = []
for p in positive { for n in negative { pairsFlat += [UInt64(p), UInt64(n)] } }
let pairCount = pairsFlat.count / 2
let verdictB = device.makeBuffer(length: max(pairCount, 1) * 4, options: .storageModeShared)!
let outLoB = device.makeBuffer(length: max(pairCount, 1) * DIM * 8, options: .storageModeShared)!
let outHiB = device.makeBuffer(length: max(pairCount, 1) * DIM * 8, options: .storageModeShared)!
if pairCount > 0 {
    dispatch(psoPair, [buf(row.map(lo)), buf(row.map(hi)), buf(flatLo), buf(flatHi), buf(masksFlat), buf(pairsFlat), verdictB, outLoB, outHiB, buf([UInt64(live0), UInt64(minShared)])], pairCount)
}

// --- host: carried rays + fresh rays, mask union on duplicates, compare as sets ---
let verdict = verdictB.contents().bindMemory(to: Int32.self, capacity: max(pairCount, 1))
let outLo = outLoB.contents().bindMemory(to: UInt64.self, capacity: max(pairCount, 1) * DIM)
let outHi = outHiB.contents().bindMemory(to: UInt64.self, capacity: max(pairCount, 1) * DIM)
func withBit(_ mask: [UInt64]) -> [UInt64] {
    var m = mask
    m[rowIndex / 64] |= 1 << UInt64(rowIndex % 64)
    return m
}
struct Key: Hashable { let ray: [Int64] }
var result: [Key: [UInt64]] = [:]
for t in positive {
    let k = Key(ray: before[t].0)
    var m = result[k] ?? [UInt64](repeating: 0, count: WORDS)
    for w in 0..<WORDS { m[w] |= before[t].1[w] }
    result[k] = m
}
for t in zero {
    let k = Key(ray: before[t].0)
    var m = result[k] ?? [UInt64](repeating: 0, count: WORDS)
    let b = withBit(before[t].1)
    for w in 0..<WORDS { m[w] |= b[w] }
    result[k] = m
}
var freshCount = 0
for k in 0..<pairCount where verdict[k] != 0 {
    freshCount += 1
    let pp = Int(pairsFlat[k * 2]), qq = Int(pairsFlat[k * 2 + 1])
    var ray = [Int64](repeating: 0, count: DIM)
    for i in 0..<DIM {
        ray[i] = Int64(bitPattern: outLo[k * DIM + i]) | (Int64(bitPattern: outHi[k * DIM + i]) << 64)
    }
    var inter = [UInt64](repeating: 0, count: WORDS)
    for w in 0..<WORDS { inter[w] = before[pp].1[w] & before[qq].1[w] }
    let m = withBit(inter)
    let key = Key(ray: ray)
    var acc = result[key] ?? [UInt64](repeating: 0, count: WORDS)
    for w in 0..<WORDS { acc[w] |= m[w] }
    result[key] = acc
}
var want: [Key: [UInt64]] = [:]
for (ray, mask) in after {
    let key = Key(ray: ray)
    var acc = want[key] ?? [UInt64](repeating: 0, count: WORDS)
    for w in 0..<WORDS { acc[w] |= mask[w] }
    want[key] = acc
}
var bad = 0
for (key, mask) in want where result[key] != mask { bad += 1 }
for (key, _) in result where want[key] == nil { bad += 1 }
print("pairs \(pairCount) fresh \(freshCount) result \(result.count) want \(want.count)")
print(bad == 0 ? "STEP_OK" : "STEP_BAD \(bad)")
