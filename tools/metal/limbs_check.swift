// limbs_check: the emitted-from-Rust `dot_sign` on the Metal GPU, checked against the exact sign on the CPU.
// Run: swiftc -O limbs_check.swift -o limbs_check && ./limbs_check <path-to-maph-binary>
import Foundation
import Metal

let device = MTLCreateSystemDefaultDevice()!
let maph = CommandLine.arguments.count > 1 ? CommandLine.arguments[1] : "maph"

let process = Process()
process.executableURL = URL(fileURLWithPath: maph)
process.arguments = ["metal", "--node", "dot_sign"]
let pipe = Pipe()
process.standardOutput = pipe
try process.run()
let emitted = String(data: pipe.fileHandleForReading.readDataToEndOfFile(), encoding: .utf8)!
process.waitUntilExit()

let wrapper = """

kernel void dots_sign(device const ulong* row_lo [[buffer(0)]], device const ulong* row_hi [[buffer(1)]],
                      device const ulong* ray_lo [[buffer(2)]], device const ulong* ray_hi [[buffer(3)]],
                      device int* out [[buffer(4)]], uint t [[thread_position_in_grid]]) {
    out[t] = dot_sign((device ulong*)row_lo, (device ulong*)row_hi,
                      (device ulong*)ray_lo + t * 49, (device ulong*)ray_hi + t * 49);
}
"""
let source = "#include <metal_stdlib>\nusing namespace metal;\n" + emitted + wrapper
let lib = try device.makeLibrary(source: source, options: nil)
let pso = try device.makeComputePipelineState(function: lib.makeFunction(name: "dots_sign")!)
let q = device.makeCommandQueue()!
let dim = 49, n = 65536
var state: UInt64 = 0x9E37_79B9_7F4A_7C15
func next() -> Int64 {
    state = state &* 6364136223846793005 &+ 1442695040888963407
    return Int64(bitPattern: state >> 20) % 1_000_000
}
var row = [Int64](repeating: 0, count: dim)
for i in 0..<dim { row[i] = next() }
var vals = [Int64](repeating: 0, count: n * dim)
for i in 0..<(n * dim) { vals[i] = next() }
func lo(_ v: Int64) -> UInt64 { UInt64(bitPattern: v) }
func hi(_ v: Int64) -> UInt64 { v < 0 ? UInt64.max : 0 }
let rowLo = device.makeBuffer(bytes: row.map(lo), length: dim * 8, options: .storageModeShared)!
let rowHi = device.makeBuffer(bytes: row.map(hi), length: dim * 8, options: .storageModeShared)!
let rayLo = device.makeBuffer(bytes: vals.map(lo), length: n * dim * 8, options: .storageModeShared)!
let rayHi = device.makeBuffer(bytes: vals.map(hi), length: n * dim * 8, options: .storageModeShared)!
let outBuf = device.makeBuffer(length: n * 4, options: .storageModeShared)!
func run() {
    let cb = q.makeCommandBuffer()!
    let enc = cb.makeComputeCommandEncoder()!
    enc.setComputePipelineState(pso)
    enc.setBuffer(rowLo, offset: 0, index: 0)
    enc.setBuffer(rowHi, offset: 0, index: 1)
    enc.setBuffer(rayLo, offset: 0, index: 2)
    enc.setBuffer(rayHi, offset: 0, index: 3)
    enc.setBuffer(outBuf, offset: 0, index: 4)
    enc.dispatchThreads(MTLSize(width: n, height: 1, depth: 1), threadsPerThreadgroup: MTLSize(width: 256, height: 1, depth: 1))
    enc.endEncoding()
    cb.commit()
    cb.waitUntilCompleted()
    if let e = cb.error {
        print("kernel error:", e)
        exit(1)
    }
}
run()
let signs = outBuf.contents().bindMemory(to: Int32.self, capacity: n)
var bad = 0
for t in 0..<64 {
    var total: Int64 = 0
    for i in 0..<dim { total += row[i] * vals[t * dim + i] }
    let want: Int32 = total > 0 ? 1 : (total < 0 ? -1 : 0)
    if signs[t] != want { bad += 1 }
}
print(bad == 0 ? "LIMBS_OK" : "LIMBS_BAD \(bad)")
for _ in 0..<2 { run() }
let t0 = CFAbsoluteTimeGetCurrent()
let reps = 5
for _ in 0..<reps { run() }
let dt = (CFAbsoluteTimeGetCurrent() - t0) / Double(reps)
print(String(format: "emitted dot_sign on GPU: %.3f ms for %d dots of dim %d → %.2f ns per dot",
             dt * 1000, n, dim, dt / Double(n) * 1e9))
