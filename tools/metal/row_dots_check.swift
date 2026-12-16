// row_dots_check: the emitted-from-Rust `row_dots` (limb pairs of row · ray_j, beano-addressed) on the GPU
// against exact integer arithmetic.
// Run: swiftc -O row_dots_check.swift -o row_dots_check && ./row_dots_check <path-to-maph-binary>
import Foundation
import Metal
let device = MTLCreateSystemDefaultDevice()!
let maph = CommandLine.arguments.count > 1 ? CommandLine.arguments[1] : "maph"
func emit(_ node: String) -> String {
    let p = Process(); p.executableURL = URL(fileURLWithPath: maph); p.arguments = ["metal", "--node", node]
    let pipe = Pipe(); p.standardOutput = pipe; try! p.run()
    let t = String(data: pipe.fileHandleForReading.readDataToEndOfFile(), encoding: .utf8)!; p.waitUntilExit(); return t
}
let source = "#include <metal_stdlib>\nusing namespace metal;\n" + emit("row_dots") + """

kernel void rows_dots(device const ulong* row_lo [[buffer(0)]], device const ulong* row_hi [[buffer(1)]],
                      device const ulong* ray_lo [[buffer(2)]], device const ulong* ray_hi [[buffer(3)]],
                      device ulong* out_lo [[buffer(4)]], device ulong* out_hi [[buffer(5)]],
                      uint t [[thread_position_in_grid]]) {
    row_dots((device ulong*)row_lo + t * 49, (device ulong*)row_hi + t * 49,
             (device ulong*)ray_lo, (device ulong*)ray_hi, out_lo + t * 128, out_hi + t * 128);
}
"""
let lib = try device.makeLibrary(source: source, options: nil)
let pso = try device.makeComputePipelineState(function: lib.makeFunction(name: "rows_dots")!)
let q = device.makeCommandQueue()!
let dim = 49, rays = 128, rows = 64, log = 6
var state: UInt64 = 0x0F1E_2D3C_4B5A_6978
func next() -> Int64 { state = state &* 6364136223846793005 &+ 1442695040888963407; return Int64(bitPattern: state >> 33) % 1_000_000 }
var row = [Int64](repeating: 0, count: rows * dim); for i in 0..<row.count { row[i] = next() }
var ray = [Int64](repeating: 0, count: rays * dim)
var slots = [Int64](repeating: 0, count: rays << log)
for j in 0..<rays { for i in 0..<dim { let v = next(); ray[j * dim + i] = v; slots[(j << log) | i] = v } }
func lo(_ v: Int64) -> UInt64 { UInt64(bitPattern: v) }
func hi(_ v: Int64) -> UInt64 { v < 0 ? UInt64.max : 0 }
func buf(_ a: [UInt64]) -> MTLBuffer { device.makeBuffer(bytes: a, length: a.count * 8, options: .storageModeShared)! }
let rl = buf(row.map(lo)), rh = buf(row.map(hi)), yl = buf(slots.map(lo)), yh = buf(slots.map(hi))
let ol = device.makeBuffer(length: rows * rays * 8, options: .storageModeShared)!
let oh = device.makeBuffer(length: rows * rays * 8, options: .storageModeShared)!
let cb = q.makeCommandBuffer()!; let enc = cb.makeComputeCommandEncoder()!
enc.setComputePipelineState(pso)
for (i, b) in [rl, rh, yl, yh, ol, oh].enumerated() { enc.setBuffer(b, offset: 0, index: i) }
enc.dispatchThreads(MTLSize(width: rows, height: 1, depth: 1), threadsPerThreadgroup: MTLSize(width: 64, height: 1, depth: 1))
enc.endEncoding(); cb.commit(); cb.waitUntilCompleted()
if let e = cb.error { print("kernel error:", e); exit(1) }
let olo = ol.contents().bindMemory(to: UInt64.self, capacity: rows * rays)
let ohi = oh.contents().bindMemory(to: UInt64.self, capacity: rows * rays)
var bad = 0
for r in 0..<4 {
    for j in 0..<rays {
        var total: Int64 = 0
        for i in 0..<dim { total += row[r * dim + i] * ray[j * dim + i] }
        if olo[r * rays + j] != lo(total) || ohi[r * rays + j] != hi(total) { bad += 1 }
    }
}
print(bad == 0 ? "ROW_DOTS_OK" : "ROW_DOTS_BAD \(bad)")
