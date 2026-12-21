import Foundation
import Metal
let maph = CommandLine.arguments.count > 1 ? CommandLine.arguments[1] : "maph"
let p = Process(); p.executableURL = URL(fileURLWithPath: maph); p.arguments = ["metal", "--node", "gcd128"]
let pipe = Pipe(); p.standardOutput = pipe; try! p.run()
let emitted = String(data: pipe.fileHandleForReading.readDataToEndOfFile(), encoding: .utf8)!; p.waitUntilExit()
let source = "#include <metal_stdlib>\nusing namespace metal;\n" + emitted + """

kernel void gcd_k(device const ulong* a [[buffer(0)]], device const ulong* b [[buffer(1)]], device ulong* out [[buffer(2)]], uint t [[thread_position_in_grid]]) {
    ulong r[2];
    gcd128(a[t * 2], a[t * 2 + 1], b[t * 2], b[t * 2 + 1], r);
    out[t * 2] = r[0]; out[t * 2 + 1] = r[1];
}
"""
let device = MTLCreateSystemDefaultDevice()!
let lib = try device.makeLibrary(source: source, options: nil)
let pso = try device.makeComputePipelineState(function: lib.makeFunction(name: "gcd_k")!)
let q = device.makeCommandQueue()!
let n = 4096
var state: UInt64 = 0xABCDEF0123456789
func next() -> UInt64 { state = state &* 6364136223846793005 &+ 1442695040888963407; return (state >> 33) % 1_000_000 + 1 }
var a = [UInt64](repeating: 0, count: n * 2)
var b = [UInt64](repeating: 0, count: n * 2)
var expect = [UInt64](repeating: 0, count: n)
func gcd(_ u0: UInt64, _ v0: UInt64) -> UInt64 { var u = u0, v = v0; while v != 0 { let t = u % v; u = v; v = t }; return u }
for i in 0..<n {
    let g = next()
    a[i * 2] = g * next(); b[i * 2] = g * next()
    a[i * 2 + 1] = 0; b[i * 2 + 1] = 0
    expect[i] = gcd(a[i * 2], b[i * 2])
}
let aB = device.makeBuffer(bytes: a, length: a.count * 8, options: .storageModeShared)!
let bB = device.makeBuffer(bytes: b, length: b.count * 8, options: .storageModeShared)!
let oB = device.makeBuffer(length: n * 16, options: .storageModeShared)!
let cb = q.makeCommandBuffer()!; let enc = cb.makeComputeCommandEncoder()!
enc.setComputePipelineState(pso); enc.setBuffer(aB, offset: 0, index: 0); enc.setBuffer(bB, offset: 0, index: 1); enc.setBuffer(oB, offset: 0, index: 2)
enc.dispatchThreads(MTLSize(width: n, height: 1, depth: 1), threadsPerThreadgroup: MTLSize(width: 64, height: 1, depth: 1))
enc.endEncoding(); cb.commit(); cb.waitUntilCompleted()
if let e = cb.error { print("kernel error:", e); exit(1) }
let out = oB.contents().bindMemory(to: UInt64.self, capacity: n * 2)
var bad = 0
for i in 0..<n { if out[i * 2] != expect[i] || out[i * 2 + 1] != 0 { bad += 1 } }
print(bad == 0 ? "GCD_OK" : "GCD_BAD \(bad)")
