// divide_check: the emitted `divide128` / `divide_ray` on the Metal GPU against Swift integer division.
// Run: swiftc -O divide_check.swift -o divide_check && ./divide_check <path-to-maph-binary>
import Foundation
import Metal
let maph = CommandLine.arguments.count > 1 ? CommandLine.arguments[1] : "maph"
let p = Process(); p.executableURL = URL(fileURLWithPath: maph); p.arguments = ["metal", "--node", "divide_ray"]
let pipe = Pipe(); p.standardOutput = pipe; try! p.run()
let emitted = String(data: pipe.fileHandleForReading.readDataToEndOfFile(), encoding: .utf8)!; p.waitUntilExit()
let source = "#include <metal_stdlib>\nusing namespace metal;\n" + emitted + """

kernel void divide_k(device const ulong* d [[buffer(0)]], device ulong* lo [[buffer(1)]], device ulong* hi [[buffer(2)]], uint t [[thread_position_in_grid]]) {
    divide_ray(d[t * 2], d[t * 2 + 1], lo + t * 49, hi + t * 49);
}
"""
let device = MTLCreateSystemDefaultDevice()!
let lib = try device.makeLibrary(source: source, options: nil)
let pso = try device.makeComputePipelineState(function: lib.makeFunction(name: "divide_k")!)
let q = device.makeCommandQueue()!
let n = 1024, dim = 49
var state: UInt64 = 0x5EED_FACE_1234_9876
func next() -> Int64 { state = state &* 6364136223846793005 &+ 1442695040888963407; return Int64(bitPattern: state >> 33) % 1_000_000 }
var d = [UInt64](repeating: 0, count: n * 2)
var vals = [Int64](repeating: 0, count: n * dim)
for i in 0..<n {
    let g = UInt64(1 + (next() % 999_999))
    d[i * 2] = g; d[i * 2 + 1] = 0
    for k in 0..<dim { vals[i * dim + k] = next() * Int64(g) }
}
var lo = vals.map { UInt64(bitPattern: $0) }
var hi = vals.map { $0 < 0 ? UInt64.max : 0 }
let dB = device.makeBuffer(bytes: d, length: d.count * 8, options: .storageModeShared)!
let loB = device.makeBuffer(bytes: lo, length: lo.count * 8, options: .storageModeShared)!
let hiB = device.makeBuffer(bytes: hi, length: hi.count * 8, options: .storageModeShared)!
let cb = q.makeCommandBuffer()!; let enc = cb.makeComputeCommandEncoder()!
enc.setComputePipelineState(pso); enc.setBuffer(dB, offset: 0, index: 0); enc.setBuffer(loB, offset: 0, index: 1); enc.setBuffer(hiB, offset: 0, index: 2)
enc.dispatchThreads(MTLSize(width: n, height: 1, depth: 1), threadsPerThreadgroup: MTLSize(width: 64, height: 1, depth: 1))
enc.endEncoding(); cb.commit(); cb.waitUntilCompleted()
if let e = cb.error { print("kernel error:", e); exit(1) }
let olo = loB.contents().bindMemory(to: UInt64.self, capacity: n * dim)
let ohi = hiB.contents().bindMemory(to: UInt64.self, capacity: n * dim)
var bad = 0
for i in 0..<32 {
    let g = Int64(d[i * 2])
    for k in 0..<dim {
        let got = Int64(bitPattern: olo[i * dim + k]) | (Int64(bitPattern: ohi[i * dim + k]) << 64)
        if got != vals[i * dim + k] / g { bad += 1 }
    }
}
print(bad == 0 ? "DIVIDE_OK" : "DIVIDE_BAD \(bad)")
