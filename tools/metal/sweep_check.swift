// sweep_check: the whole ridge sweep of (2,2,2,2) on the GPU against `sweep_oracle.txt` (written by
// `SWEEP_ORACLE=... cargo test sweep_oracle` from sweep_state). Each row: signs from the emitted `dot_sign`,
// fresh rays from the emitted `pair_if_adjacent`, carried rays and dedupe on the host; masks union on duplicates.
// Prints SWEEP_OK when the final (ray, mask) set equals `sweep_state`'s.
// Run: swiftc -O sweep_check.swift -o sweep_check && ./sweep_check <maph-binary> [oracle-dir]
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
let signLib = library("dot_sign", """

kernel void sk(device const ulong* row_lo [[buffer(0)]], device const ulong* row_hi [[buffer(1)]],
               device const ulong* rays_lo [[buffer(2)]], device const ulong* rays_hi [[buffer(3)]],
               device int* out [[buffer(4)]], uint t [[thread_position_in_grid]]) {
    ulong rl[49]; ulong rh[49]; ulong xl[49]; ulong xh[49];
    for (uint i = 0; i < 49; i++) { rl[i] = row_lo[i]; rh[i] = row_hi[i]; xl[i] = rays_lo[t * 49 + i]; xh[i] = rays_hi[t * 49 + i]; }
    out[t] = dot_sign(rl, rh, xl, xh);
}
""")
let pairLib = library("pair_if_adjacent", """

kernel void pk(device const ulong* row_lo [[buffer(0)]], device const ulong* row_hi [[buffer(1)]],
               device const ulong* flat_lo [[buffer(2)]], device const ulong* flat_hi [[buffer(3)]],
               device const ulong* masks [[buffer(4)]], device const ulong* pairs [[buffer(5)]],
               device int* verdict [[buffer(6)]], device ulong* out_lo [[buffer(7)]], device ulong* out_hi [[buffer(8)]],
               device const ulong* params [[buffer(9)]], uint t [[thread_position_in_grid]]) {
    ulong live = params[0]; ulong min_shared = params[1];
    ulong rl[49]; ulong rh[49]; ulong fl[8192]; ulong fh[8192]; ulong mk[1024]; ulong ol[49]; ulong oh[49];
    for (uint i = 0; i < 49; i++) { rl[i] = row_lo[i]; rh[i] = row_hi[i]; }
    for (ulong i = 0; i < live * 64ul; i++) { fl[i] = flat_lo[i]; fh[i] = flat_hi[i]; }
    for (ulong i = 0; i < live * 4ul; i++) { mk[i] = masks[i]; }
    ulong p = pairs[t * 2]; ulong qq = pairs[t * 2 + 1];
    int v = pair_if_adjacent(rl, rh, fl, fh, mk, live, p, qq, min_shared, ol, oh);
    verdict[t] = v;
    if (v != 0) { for (uint i = 0; i < 49; i++) { out_lo[t * 49 + i] = ol[i]; out_hi[t * 49 + i] = oh[i]; } }
}
""")
let psoSign = try device.makeComputePipelineState(function: signLib.makeFunction(name: "sk")!)
let psoPair = try device.makeComputePipelineState(function: pairLib.makeFunction(name: "pk")!)
func lo(_ v: Int64) -> UInt64 { UInt64(bitPattern: v) }
func hi(_ v: Int64) -> UInt64 { v < 0 ? UInt64.max : 0 }
func buf(_ a: [UInt64]) -> MTLBuffer { device.makeBuffer(bytes: a, length: max(a.count, 1) * 8, options: .storageModeShared)! }
func dispatch(_ pso: MTLComputePipelineState, _ buffers: [MTLBuffer], _ threads: Int, _ group: Int) {
    let cb = q.makeCommandBuffer()!; let enc = cb.makeComputeCommandEncoder()!
    enc.setComputePipelineState(pso)
    for (i, b) in buffers.enumerated() { enc.setBuffer(b, offset: 0, index: i) }
    enc.dispatchThreads(MTLSize(width: threads, height: 1, depth: 1), threadsPerThreadgroup: MTLSize(width: min(64, group), height: 1, depth: 1))
    enc.endEncoding(); cb.commit(); cb.waitUntilCompleted()
    if let e = cb.error { print("kernel error:", e); exit(1) }
}
struct State { var rays: [[Int64]]; var masks: [[UInt64]] }
func parseState(_ lines: ArraySlice<Substring>, _ count: Int) -> State {
    var st = State(rays: [], masks: [])
    for line in lines.prefix(count) {
        let parts = line.split(separator: "|")
        st.rays.append(parts[0].split(separator: " ").dropFirst().map { Int64($0)! })
        st.masks.append(parts[1].split(separator: " ").map { UInt64($0)! })
    }
    return st
}
// --- oracle ---
let lines = Array(try String(contentsOfFile: dir + "/sweep_oracle.txt", encoding: .utf8).split(separator: "\n"))
var minShared = 0, pending = 0
var rowIdx: [Int] = [], rowVals: [[Int64]] = []
var initialCount = 0, finalCount = 0, initialStart = 0, finalStart = 0
var stateStarts: [Int] = []
for (n, line) in lines.enumerated() {
    let f = line.split(separator: " ")
    switch f[0] {
    case "min_shared": minShared = Int(f[1])!
    case "pending": pending = Int(f[1])!
    case "row": rowIdx.append(Int(f[1])!); rowVals.append(f.dropFirst(2).map { Int64($0)! })
    case "initial": initialCount = Int(f[1])!; initialStart = n + 1
    case "final": finalCount = Int(f[1])!; finalStart = n + 1
    case "state": stateStarts.append(n + 1)
    default: break
    }
}
let initial = parseState(lines[initialStart...], initialCount)
let expected = parseState(lines[finalStart...], finalCount)
precondition(rowIdx.count == pending)

func step(row: [Int64], rowIndex: Int, st: State) -> State {
    let live = st.rays.count
    // signs
    let signsB = device.makeBuffer(length: live * 4, options: .storageModeShared)!
    dispatch(psoSign, [buf(row.map(lo)), buf(row.map(hi)), buf(st.rays.flatMap { $0.map(lo) }), buf(st.rays.flatMap { $0.map(hi) }), signsB], live, 64)
    let signs = signsB.contents().bindMemory(to: Int32.self, capacity: live)
    var positive: [Int] = [], negative: [Int] = [], zero: [Int] = []
    for t in 0..<live { if signs[t] > 0 { positive.append(t) } else if signs[t] < 0 { negative.append(t) } else { zero.append(t) } }
    // pairs
    var pairsFlat: [UInt64] = []
    for p in positive { for n in negative { pairsFlat += [UInt64(p), UInt64(n)] } }
    let pairCount = pairsFlat.count / 2
    var verdictB = device.makeBuffer(length: 4, options: .storageModeShared)!
    var outLoB = device.makeBuffer(length: 8, options: .storageModeShared)!
    var outHiB = device.makeBuffer(length: 8, options: .storageModeShared)!
    if pairCount > 0 {
        var flatLo = [UInt64](repeating: 0, count: 128 * 64), flatHi = flatLo
        for t in 0..<live { for i in 0..<DIM { flatLo[(t << LOG) | i] = lo(st.rays[t][i]); flatHi[(t << LOG) | i] = hi(st.rays[t][i]) } }
        var masksFlat: [UInt64] = []
        for m in st.masks { masksFlat += m }
        verdictB = device.makeBuffer(length: pairCount * 4, options: .storageModeShared)!
        outLoB = device.makeBuffer(length: pairCount * DIM * 8, options: .storageModeShared)!
        outHiB = device.makeBuffer(length: pairCount * DIM * 8, options: .storageModeShared)!
        dispatch(psoPair, [buf(row.map(lo)), buf(row.map(hi)), buf(flatLo), buf(flatHi), buf(masksFlat), buf(pairsFlat), verdictB, outLoB, outHiB, buf([UInt64(live), UInt64(minShared)])], pairCount, 64)
    } else {
        verdictB = device.makeBuffer(length: 4, options: .storageModeShared)!
    }
    // host: merge carried + fresh, dedupe with mask union
    let verdict = verdictB.contents().bindMemory(to: Int32.self, capacity: max(pairCount, 1))
    let outLo = outLoB.contents().bindMemory(to: UInt64.self, capacity: max(pairCount, 1) * DIM)
    let outHi = outHiB.contents().bindMemory(to: UInt64.self, capacity: max(pairCount, 1) * DIM)
    func withBit(_ m: [UInt64]) -> [UInt64] { var x = m; x[rowIndex / 64] |= 1 << UInt64(rowIndex % 64); return x }
    var order: [[Int64]] = []
    var table: [[Int64]: [UInt64]] = [:]
    func merge(_ ray: [Int64], _ mask: [UInt64]) {
        if var acc = table[ray] { for w in 0..<WORDS { acc[w] |= mask[w] }; table[ray] = acc }
        else { table[ray] = mask; order.append(ray) }
    }
    for t in positive { merge(st.rays[t], st.masks[t]) }
    for t in zero { merge(st.rays[t], withBit(st.masks[t])) }
    for k in 0..<pairCount where verdict[k] != 0 {
        let pp = Int(pairsFlat[k * 2]), qq = Int(pairsFlat[k * 2 + 1])
        var ray = [Int64](repeating: 0, count: DIM)
        for i in 0..<DIM { ray[i] = Int64(bitPattern: outLo[k * DIM + i]) | (Int64(bitPattern: outHi[k * DIM + i]) << 64) }
        var inter = [UInt64](repeating: 0, count: WORDS)
        for w in 0..<WORDS { inter[w] = st.masks[pp][w] & st.masks[qq][w] }
        merge(ray, withBit(inter))
    }
    return State(rays: order, masks: order.map { table[$0]! })
}

var st = initial
func asTable(_ s: State) -> [[Int64]: [UInt64]] {
    var t: [[Int64]: [UInt64]] = [:]
    for i in 0..<s.rays.count {
        if var acc = t[s.rays[i]] { for w in 0..<WORDS { acc[w] |= s.masks[i][w] }; t[s.rays[i]] = acc } else { t[s.rays[i]] = s.masks[i] }
    }
    return t
}
var firstBad = -1
for k in 0..<pending {
    st = step(row: rowVals[k], rowIndex: rowIdx[k], st: st)
    let count = Int(lines[stateStarts[k] - 1].split(separator: " ")[2])!
    let want = asTable(parseState(lines[stateStarts[k]...], count))
    let got = asTable(st)
    if got != want {
        if firstBad < 0 {
            firstBad = k + 1
            print("first mismatch after row \(rowIdx[k]) (state \(k + 1)): got \(got.count) want \(want.count)")
            for (key, m) in want where got[key] != m { print("  ray", Array(key[0..<9]), "want", m, "got", got[key] ?? []) }
            for (key, _) in got where want[key] == nil { print("  extra", Array(key[0..<9])) }
        }
    }
}
var want: [[Int64]: [UInt64]] = [:]
for t in 0..<expected.rays.count {
    let key = expected.rays[t]
    if var acc = want[key] { for w in 0..<WORDS { acc[w] |= expected.masks[t][w] }; want[key] = acc } else { want[key] = expected.masks[t] }
}
var bad = 0
var got: [[Int64]: [UInt64]] = [:]
for t in 0..<st.rays.count { got[st.rays[t]] = st.masks[t] }
for (k, m) in want where got[k] != m { bad += 1 }
for (k, _) in got where want[k] == nil { bad += 1 }
print("rows \(pending) final rays \(st.rays.count) want \(expected.rays.count)")
print(bad == 0 ? "SWEEP_OK" : "SWEEP_BAD \(bad)")
