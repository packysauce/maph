// combine_check: the emitted-from-Rust `combine_rays` (the contraction i_a(p ∧ q) = (a·p) q − (a·q) p) on the
// Metal GPU, checked against exact integer arithmetic.
// Run: swiftc -O combine_check.swift -o combine_check && ./combine_check <path-to-maph-binary>
import Foundation
import Metal

let device = MTLCreateSystemDefaultDevice()!
let maph = CommandLine.arguments.count > 1 ? CommandLine.arguments[1] : "maph"
func emit(_ node: String) -> String {
    let process = Process()
    process.executableURL = URL(fileURLWithPath: maph)
    process.arguments = ["metal", "--node", node]
    let pipe = Pipe()
    process.standardOutput = pipe
    try! process.run()
    let text = String(data: pipe.fileHandleForReading.readDataToEndOfFile(), encoding: .utf8)!
    process.waitUntilExit()
    return text
}
let emitted = emit("combine_rays")
let wrapper = """

kernel void combine_k(device const ulong* plo [[buffer(0)]], device const ulong* phi [[buffer(1)]],
                      device const ulong* qlo [[buffer(2)]], device const ulong* qhi [[buffer(3)]],
                      device const ulong* dplo [[buffer(4)]], device const ulong* dphi [[buffer(5)]],
                      device const ulong* dqlo [[buffer(6)]], device const ulong* dqhi [[buffer(7)]],
                      device ulong* olo [[buffer(8)]], device ulong* ohi [[buffer(9)]],
                      uint t [[thread_position_in_grid]]) {
    combine_rays(dplo[t], dphi[t], (device ulong*)qlo + t * 49, (device ulong*)qhi + t * 49,
                 dqlo[t], dqhi[t], (device ulong*)plo + t * 49, (device ulong*)phi + t * 49,
                 olo + t * 49, ohi + t * 49);
}
"""
let source = "#include <metal_stdlib>\nusing namespace metal;\n" + emitted + wrapper
let lib = try device.makeLibrary(source: source, options: nil)
let pso = try device.makeComputePipelineState(function: lib.makeFunction(name: "combine_k")!)
let q = device.makeCommandQueue()!
let dim = 49, count = 4096
var state: UInt64 = 0xC0FFEE_1234_5678
func next(_ bound: Int64) -> Int64 {
    state = state &* 6364136223846793005 &+ 1442695040888963407
    return Int64(bitPattern: state >> 33) % bound
}
func lo(_ v: Int64) -> UInt64 { UInt64(bitPattern: v) }
func hi(_ v: Int64) -> UInt64 { v < 0 ? UInt64.max : 0 }
var p = [Int64](repeating: 0, count: count * dim)
var qq = [Int64](repeating: 0, count: count * dim)
var dp = [Int64](repeating: 0, count: count)
var dq = [Int64](repeating: 0, count: count)
for i in 0..<p.count { p[i] = next(61) - 30; qq[i] = next(61) - 30 }
for i in 0..<count { dp[i] = next(2001) - 1000; dq[i] = next(2001) - 1000 }
func buf(_ a: [UInt64]) -> MTLBuffer { device.makeBuffer(bytes: a, length: a.count * 8, options: .storageModeShared)! }
func buf(_ a: [Int64]) -> MTLBuffer { device.makeBuffer(bytes: a.map { UInt64(bitPattern: $0) }, length: a.count * 8, options: .storageModeShared)! }
let pLo = buf(p.map(lo)), pHi = buf(p.map(hi)), qLo = buf(qq.map(lo)), qHi = buf(qq.map(hi))
let dpLo = buf(dp.map(lo)), dpHi = buf(dp.map(hi)), dqLo = buf(dq.map(lo)), dqHi = buf(dq.map(hi))
let oLo = device.makeBuffer(length: count * dim * 8, options: .storageModeShared)!
let oHi = device.makeBuffer(length: count * dim * 8, options: .storageModeShared)!
func run() {
    let cb = q.makeCommandBuffer()!
    let enc = cb.makeComputeCommandEncoder()!
    enc.setComputePipelineState(pso)
    for (i, b) in [pLo, pHi, qLo, qHi, dpLo, dpHi, dqLo, dqHi, oLo, oHi].enumerated() {
        enc.setBuffer(b, offset: 0, index: i)
    }
    enc.dispatchThreads(MTLSize(width: count, height: 1, depth: 1), threadsPerThreadgroup: MTLSize(width: 64, height: 1, depth: 1))
    enc.endEncoding()
    cb.commit()
    cb.waitUntilCompleted()
    if let e = cb.error { print("kernel error:", e); exit(1) }
}
run()
let olo = oLo.contents().bindMemory(to: UInt64.self, capacity: count * dim)
let ohi = oHi.contents().bindMemory(to: UInt64.self, capacity: count * dim)
var bad = 0
for t in 0..<32 {
    for k in 0..<dim {
        let want = dp[t] * qq[t * dim + k] - dq[t] * p[t * dim + k]
        if olo[t * dim + k] != lo(want) || ohi[t * dim + k] != hi(want) { bad += 1 }
    }
}
print(bad == 0 ? "COMBINE_OK" : "COMBINE_BAD \(bad)")
for _ in 0..<2 { run() }
let t0 = CFAbsoluteTimeGetCurrent()
let reps = 7
for _ in 0..<reps { run() }
let dt = (CFAbsoluteTimeGetCurrent() - t0) / Double(reps)
print(String(format: "emitted combine_rays on GPU: %.3f ms for %d contractions of dim %d → %.2f ns per contraction", dt * 1000, count, dim, dt / Double(count) * 1e9))
