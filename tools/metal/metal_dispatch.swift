// metal_dispatch: a stateless Metal kernel dispatcher for maph's DD (`SWEEP_RUNNER` hook).
//
// It holds no sweep state. It compiles the two kernels once (dot_sign wrapped as `sk`, pair_if_adjacent
// wrapped as `pk`) and answers two requests from its stdin, line-oriented:
//
//   signs <live>
//   row <49 decimal values>
//   ray <49 decimal values>          (live lines, signed 128-bit decimal)
//   end
//   ->  signs <live ints>
//
//   pairs <live> <min_shared>
//   row <49 values>
//   ray <49 values> | <4 mask words>  (live lines)
//   pos <indices...>
//   neg <indices...>
//   end
//   ->  n <hits>
//       v <p> <q> <49 lo hi pairs>    (one line per hit)
//       done
//
// The row loop, ray list, dedupe and masks live in Rust (sweep_state); this process only dispatches.
import Foundation
import Metal

let maph = ProcessInfo.processInfo.environment["MAPH_BIN"] ?? "/Users/packy/src/maph/target/release/maph"
func emit(_ node: String) -> String {
    let p = Process(); p.executableURL = URL(fileURLWithPath: maph); p.arguments = ["metal", "--node", node]
    let pipe = Pipe(); p.standardOutput = pipe; try! p.run()
    let t = String(data: pipe.fileHandleForReading.readDataToEndOfFile(), encoding: .utf8)!
    p.waitUntilExit()
    return t
}
guard let device = MTLCreateSystemDefaultDevice(), let q = device.makeCommandQueue() else {
    FileHandle.standardError.write("no Metal device\n".data(using: .utf8)!)
    exit(2)
}
func library(_ node: String, _ wrappers: String) -> MTLLibrary {
    do {
        return try device.makeLibrary(
            source: "#include <metal_stdlib>\nusing namespace metal;\n" + emit(node) + wrappers,
            options: nil)
    } catch {
        FileHandle.standardError.write("LIB ERROR (\(node)): \(error)\n".data(using: .utf8)!)
        exit(2)
    }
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
               device ulong* flat_lo [[buffer(2)]], device ulong* flat_hi [[buffer(3)]],
               device ulong* masks [[buffer(4)]], device const ulong* pairs [[buffer(5)]],
               device int* verdict [[buffer(6)]], device ulong* out_lo [[buffer(7)]], device ulong* out_hi [[buffer(8)]],
               device const ulong* params [[buffer(9)]], uint t [[thread_position_in_grid]]) {
    ulong live = params[0]; ulong min_shared = params[1];
    ulong rl[49]; ulong rh[49]; ulong ol[49]; ulong oh[49];
    for (uint i = 0; i < 49; i++) { rl[i] = row_lo[i]; rh[i] = row_hi[i]; }
    ulong p = pairs[t * 2]; ulong qq = pairs[t * 2 + 1];
    int v = pair_if_adjacent(rl, rh, flat_lo, flat_hi, masks, live, p, qq, min_shared, ol, oh);
    verdict[t] = v;
    if (v != 0) { for (uint i = 0; i < 49; i++) { out_lo[t * 49 + i] = ol[i]; out_hi[t * 49 + i] = oh[i]; } }
}
""")
let psoSign = try device.makeComputePipelineState(function: signLib.makeFunction(name: "sk")!)
let psoPair = try device.makeComputePipelineState(function: pairLib.makeFunction(name: "pk")!)

func lo(_ v: Int128) -> UInt64 { UInt64(truncatingIfNeeded: v) }
func hi(_ v: Int128) -> UInt64 { UInt64(truncatingIfNeeded: v >> 64) }
func limb(_ lo: UInt64, _ hi: UInt64) -> Int128 {
    Int128(bitPattern: (UInt128(hi) << 64) | UInt128(lo))
}
func buf(_ a: [UInt64]) -> MTLBuffer {
    device.makeBuffer(bytes: a, length: max(a.count, 1) * 8, options: .storageModeShared)!
}

func dispatch(_ pso: MTLComputePipelineState, _ buffers: [MTLBuffer], _ count: Int, _ tg: Int) {
    guard count > 0 else { return }
    let cb = q.makeCommandBuffer()!
    let enc = cb.makeComputeCommandEncoder()!
    enc.setComputePipelineState(pso)
    for (i, b) in buffers.enumerated() { enc.setBuffer(b, offset: 0, index: i) }
    // Exact thread count: a rounded-up threadgroup would run threads past `count` and let them write
    // outside the out_lo/out_hi buffers (which showed up as corrupted high limbs).
    enc.dispatchThreads(
        MTLSize(width: count, height: 1, depth: 1),
        threadsPerThreadgroup: MTLSize(width: min(tg, max(count, 1)), height: 1, depth: 1))
    enc.endEncoding()
    cb.commit()
    cb.waitUntilCompleted()
    if let e = cb.error {
        FileHandle.standardError.write("kernel failed: \(e)\n".data(using: .utf8)!)
        exit(8)
    }
}

func pad49(_ v: [Int128]) -> [Int128] {
    var out = v
    while out.count < DIM { out.append(0) }
    if out.count > DIM { out = Array(out.prefix(DIM)) }
    return out
}

let stdout = FileHandle.standardOutput
func out(_ s: String) { stdout.write(s.data(using: .utf8)!) }

while let header = readLine() {
    let h = header.split(separator: " ")
    if h.isEmpty { continue }
    var row: [Int128] = []
    var rays: [[Int128]] = []
    var masks: [[UInt64]] = []
    var pos: [Int] = []
    var neg: [Int] = []
    var minShared = 0
    var gotPos = false
    while let line = readLine() {
        let f = line.split(separator: " ")
        if f.isEmpty { continue }
        switch f[0] {
        case "row": row = pad49(f.dropFirst().map { Int128($0)! })
        case "ray":
            let parts = line.split(separator: "|")
            rays.append(pad49(parts[0].split(separator: " ").dropFirst().map { Int128($0)! }))
            if parts.count > 1 { masks.append(parts[1].split(separator: " ").map { UInt64($0)! }) }
        case "pos": pos = f.dropFirst().map { Int($0)! }; gotPos = true
        case "neg": neg = f.dropFirst().map { Int($0)! }
        case "end": break
        default: break
        }
        if f[0] == "end" { break }
    }
    switch h[0] {
    case "signs":
        let live = Int(h[1])!
        if row.isEmpty || live == 0 { out("signs\n"); continue }
        let rl = buf(row.map(lo)), rh = buf(row.map(hi))
        let rlo = buf(rays.flatMap { $0.map(lo) }), rhi = buf(rays.flatMap { $0.map(hi) })
        let outB = device.makeBuffer(length: max(live, 1) * 4, options: .storageModeShared)!
        dispatch(psoSign, [rl, rh, rlo, rhi, outB], live, 64)
        let signs = outB.contents().bindMemory(to: Int32.self, capacity: live)
        var s = "signs"
        for t in 0..<live { s += " \(signs[t])" }
        s += "\n"
        out(s)
    case "pairs":
        let live = Int(h[1])!
        minShared = Int(h[2])!
        if row.isEmpty || live == 0 || !gotPos || pos.isEmpty || neg.isEmpty {
            out("n 0\ndone\n")
            continue
        }
        let rl = buf(row.map(lo)), rh = buf(row.map(hi))
        var flatLo = [UInt64](repeating: 0, count: live * 64), flatHi = flatLo
        for t in 0..<live {
            let r = rays[t]
            for i in 0..<min(DIM, r.count) {
                flatLo[(t << LOG) | i] = lo(r[i])
                flatHi[(t << LOG) | i] = hi(r[i])
            }
        }
        var masksFlat: [UInt64] = []
        masksFlat.reserveCapacity(live * WORDS)
        for m in masks { masksFlat += m }
        let params = buf([UInt64(live), UInt64(minShared)])
        let chunk = 262144
        let total = pos.count * neg.count
        var hits: [String] = []
        var start = 0
        while start < total {
            autoreleasepool {
                let n = min(chunk, total - start)
                var pairsFlat = [UInt64](repeating: 0, count: n * 2)
                for k in 0..<n {
                    let idx = start + k
                    pairsFlat[2 * k] = UInt64(pos[idx / neg.count])
                    pairsFlat[2 * k + 1] = UInt64(neg[idx % neg.count])
                }
                let verdictB = device.makeBuffer(length: n * 4, options: .storageModeShared)!
                let outLoB = device.makeBuffer(length: n * DIM * 8, options: .storageModeShared)!
                let outHiB = device.makeBuffer(length: n * DIM * 8, options: .storageModeShared)!
                dispatch(psoPair, [rl, rh, buf(flatLo), buf(flatHi), buf(masksFlat), buf(pairsFlat),
                                   verdictB, outLoB, outHiB, params], n, 64)
                let verdict = verdictB.contents().bindMemory(to: Int32.self, capacity: n)
                let ole = outLoB.contents().bindMemory(to: UInt64.self, capacity: n * DIM)
                let ohe = outHiB.contents().bindMemory(to: UInt64.self, capacity: n * DIM)
                for k in 0..<n where verdict[k] != 0 {
                    let p = pairsFlat[2 * k], qq = pairsFlat[2 * k + 1]
                    var line = "v \(p) \(qq)"
                    for i in 0..<DIM { line += " \(ole[k * DIM + i]) \(ohe[k * DIM + i])" }
                    if ProcessInfo.processInfo.environment["MDPRINT"] != nil && hits.isEmpty {
                        FileHandle.standardError.write("HIT: \(line)\n".data(using: .utf8)!)
                    }
                    hits.append(line)
                }
            }
            start += chunk
        }
        var reply = "n \(hits.count)\n"
        for line in hits { reply += line + "\n" }
        reply += "done\n"
        out(reply)
    default:
        out("error unknown request\n")
    }
}
