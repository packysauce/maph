// sweep_runner: a persistent GPU sweep runner for maph's `SWEEP_RUNNER` hook. Reads requests on stdin:
//   begin <dim> <min_shared> <pending>
//   row <i> <49 values>            (pending lines)
//   initial <n>
//   ray <49 values> | <4 mask words>   (n lines)
//   end
// Writes `final <n>`, n lines `ray ... | ...`, then `done`. One Metal library compiled at startup; the
// sweep of each request runs with the emitted dot_sign and pair_if_adjacent kernels.
import Foundation
import Metal
let maph = ProcessInfo.processInfo.environment["MAPH_BIN"] ?? "/Users/packy/src/maph/target/release/maph"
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
func buf(_ a: [UInt64]) -> MTLBuffer { device.makeBuffer(bytes: a, length: max(a.count, 1) * 8, options: .storageModeShared)! }
func dispatch(_ pso: MTLComputePipelineState, _ buffers: [MTLBuffer], _ threads: Int, _ group: Int) {
    let cb = q.makeCommandBuffer()!; let enc = cb.makeComputeCommandEncoder()!
    enc.setComputePipelineState(pso)
    for (i, b) in buffers.enumerated() { enc.setBuffer(b, offset: 0, index: i) }
    enc.dispatchThreads(MTLSize(width: threads, height: 1, depth: 1), threadsPerThreadgroup: MTLSize(width: min(64, group), height: 1, depth: 1))
    enc.endEncoding(); cb.commit(); cb.waitUntilCompleted()
    if let e = cb.error { print("kernel error:", e); exit(1) }
}
struct State { var rays: [[Int128]]; var masks: [[UInt64]] }
func parseState(_ lines: ArraySlice<Substring>, _ count: Int) -> State {
    var st = State(rays: [], masks: [])
    for line in lines.prefix(count) {
        let parts = line.split(separator: "|")
        st.rays.append(parts[0].split(separator: " ").dropFirst().map { Int128($0)! })
        st.masks.append(parts[1].split(separator: " ").map { UInt64($0)! })
    }
    return st
}
func step(row: [Int128], rowIndex: Int, st: State, minShared: Int) -> State {
    let live = st.rays.count
    // signs
    let signsB = device.makeBuffer(length: live * 4, options: .storageModeShared)!
    dispatch(psoSign, [buf(row.map(lo)), buf(row.map(hi)), buf(st.rays.flatMap { $0.map(lo) }), buf(st.rays.flatMap { $0.map(hi) }), signsB], live, 64)
    let signs = signsB.contents().bindMemory(to: Int32.self, capacity: live)
    var positive: [Int] = [], negative: [Int] = [], zero: [Int] = []
    for t in 0..<live { if signs[t] > 0 { positive.append(t) } else if signs[t] < 0 { negative.append(t) } else { zero.append(t) } }
    func withBit(_ m: [UInt64]) -> [UInt64] { var x = m; x[rowIndex / 64] |= 1 << UInt64(rowIndex % 64); return x }
    var order: [[Int128]] = []
    var table: [[Int128]: [UInt64]] = [:]
    func merge(_ ray: [Int128], _ mask: [UInt64]) {
        if var acc = table[ray] { for w in 0..<WORDS { acc[w] |= mask[w] }; table[ray] = acc }
        else { table[ray] = mask; order.append(ray) }
    }
    for t in positive { merge(st.rays[t], st.masks[t]) }
    for t in zero { merge(st.rays[t], withBit(st.masks[t])) }
    let neg = negative.count
    let pairCount = positive.count * neg
    if pairCount > 0 {
        var flatLo = [UInt64](repeating: 0, count: live * 64), flatHi = flatLo
        for t in 0..<live { for i in 0..<DIM { flatLo[(t << LOG) | i] = lo(st.rays[t][i]); flatHi[(t << LOG) | i] = hi(st.rays[t][i]) } }
        var masksFlat: [UInt64] = []
        for m in st.masks { masksFlat += m }
        let chunk = 262144
        var start = 0
        while start < pairCount {
            let n = min(chunk, pairCount - start)
            var pairsFlat = [UInt64](repeating: 0, count: 2 * n)
            for k in 0..<n {
                let idx = start + k
                pairsFlat[2 * k] = UInt64(positive[idx / neg])
                pairsFlat[2 * k + 1] = UInt64(negative[idx % neg])
            }
            let verdictB = device.makeBuffer(length: n * 4, options: .storageModeShared)!
            let outLoB = device.makeBuffer(length: n * DIM * 8, options: .storageModeShared)!
            let outHiB = device.makeBuffer(length: n * DIM * 8, options: .storageModeShared)!
            dispatch(psoPair, [buf(row.map(lo)), buf(row.map(hi)), buf(flatLo), buf(flatHi), buf(masksFlat), buf(pairsFlat), verdictB, outLoB, outHiB, buf([UInt64(live), UInt64(minShared)])], n, 64)
            let verdict = verdictB.contents().bindMemory(to: Int32.self, capacity: n)
            let outLo = outLoB.contents().bindMemory(to: UInt64.self, capacity: n * DIM)
            let outHi = outHiB.contents().bindMemory(to: UInt64.self, capacity: n * DIM)
            for k in 0..<n where verdict[k] != 0 {
                let pp = Int(pairsFlat[k * 2]), qq = Int(pairsFlat[k * 2 + 1])
                var ray = [Int128](repeating: 0, count: DIM)
                for i in 0..<DIM {
                    let limbs = (UInt128(outHi[k * DIM + i]) << 64) | UInt128(outLo[k * DIM + i])
                    ray[i] = Int128(bitPattern: limbs)
                }
                var inter = [UInt64](repeating: 0, count: WORDS)
                for w in 0..<WORDS { inter[w] = st.masks[pp][w] & st.masks[qq][w] }
                merge(ray, withBit(inter))
            }
            start += n
        }
    }
    return State(rays: order, masks: order.map { table[$0]! })
}


func parseRequest() -> (rows: [Int], rowVals: [[Int128]], initial: State, minShared: Int)? {
    var minShared = 0
    var rowIdx: [Int] = []
    var rowVals: [[Int128]] = []
    var initial = State(rays: [], masks: [])
    var count = 0
    var readingInitial = false
    while let line = readLine() {
        let f = line.split(separator: " ")
        if f.isEmpty { continue }
        switch f[0] {
        case "begin": minShared = Int(f[2])!
        case "row": rowIdx.append(Int(f[1])!); rowVals.append(f.dropFirst(2).map { Int128($0)! })
        case "initial": count = Int(f[1])!; readingInitial = true
        case "ray":
            if !readingInitial { return nil }
            let parts = line.split(separator: "|")
            initial.rays.append(parts[0].split(separator: " ").dropFirst().map { Int128($0)! })
            initial.masks.append(parts[1].split(separator: " ").map { UInt64($0)! })
        case "end":
            return (rowIdx, rowVals, State(rays: initial.rays, masks: initial.masks), minShared)
        default: break
        }
        _ = count
    }
    return nil
}

let sweepCap = Int(ProcessInfo.processInfo.environment["SWEEP_CAP"] ?? "") ?? 20_000
let trace = ProcessInfo.processInfo.environment["SWEEP_TRACE"] != nil
func err(_ s: String) {
    FileHandle.standardError.write((s + "\n").data(using: .utf8)!)
}
while let req = parseRequest() {
    var st = req.initial
    if trace {
        err("req: rows \(req.rows.count) initial \(st.rays.count) minShared \(req.minShared) cap \(sweepCap)")
    }
    var capped = false
    for k in 0..<req.rows.count {
        st = step(row: req.rowVals[k], rowIndex: req.rows[k], st: st, minShared: req.minShared)
        if trace {
            err("row \(req.rows[k]) -> \(st.rays.count) rays")
        }
        if st.rays.count > sweepCap {
            err("capped at \(st.rays.count) rays after \(k + 1) rows")
            capped = true
            break
        }
    }
    if capped {
        print("capped \(st.rays.count)")
        fflush(stdout)
        continue
    }
    print("final \(st.rays.count)")
    for t in 0..<st.rays.count {
        let ray = st.rays[t].map { String($0) }.joined(separator: " ")
        let mask = st.masks[t].prefix(4).map { String($0) }.joined(separator: " ")
        print("ray \(ray) | \(mask)")
    }
    print("done")
    fflush(stdout)
}
