// row_signs_check: the emitted-from-Rust `row_signs` (one thread per row, 128 rays) on the Metal GPU,
// checked against the exact sign on the CPU.
// Run: swiftc -O row_signs_check.swift -o row_signs_check && ./row_signs_check <path-to-maph-binary>
import Foundation
import Metal

let device = MTLCreateSystemDefaultDevice()!
let maph = CommandLine.arguments.count > 1 ? CommandLine.arguments[1] : "maph"
let process = Process()
process.executableURL = URL(fileURLWithPath: maph)
process.arguments = ["metal", "--node", "row_signs"]
let pipe = Pipe()
process.standardOutput = pipe
try process.run()
let emitted = String(data: pipe.fileHandleForReading.readDataToEndOfFile(), encoding: .utf8)!
process.waitUntilExit()

let wrapper = """

kernel void rows(device const ulong* row_lo [[buffer(0)]], device const ulong* row_hi [[buffer(1)]],
                 device const ulong* ray_lo [[buffer(2)]], device const ulong* ray_hi [[buffer(3)]],
                 device long* out [[buffer(4)]], uint t [[thread_position_in_grid]]) {
    row_signs((device ulong*)row_lo + t * 49, (device ulong*)row_hi + t * 49,
              (device ulong*)ray_lo, (device ulong*)ray_hi, out + t * 128);
}
"""
let source = "#include <metal_stdlib>\nusing namespace metal;\n" + emitted + wrapper
let lib = try device.makeLibrary(source: source, options: nil)
let pso = try device.makeComputePipelineState(function: lib.makeFunction(name: "rows")!)
let q = device.makeCommandQueue()!
let dim = 49, rays = 128, rows = 8192, log = 6
var state: UInt64 = 0x1234_5678_9ABC_DEF1
func next() -> Int64 {
    state = state &* 6364136223846793005 &+ 1442695040888963407
    return Int64(bitPattern: state >> 21) % 1_000_000
}
// the beano layout: ray j, entry i at (j << log) | i
var rayVals = [Int64](repeating: 0, count: rays * dim)
var raySlots = [Int64](repeating: 0, count: rays << log)
for j in 0..<rays { for i in 0..<dim { let v = next(); rayVals[j * dim + i] = v; raySlots[(j << log) | i] = v } }
var rowVals = [Int64](repeating: 0, count: rows * dim)
for i in 0..<rowVals.count { rowVals[i] = next() }
func lo(_ v: Int64) -> UInt64 { UInt64(bitPattern: v) }
func hi(_ v: Int64) -> UInt64 { v < 0 ? UInt64.max : 0 }
let rowLo = device.makeBuffer(bytes: rowVals.map(lo), length: rows * dim * 8, options: .storageModeShared)!
let rowHi = device.makeBuffer(bytes: rowVals.map(hi), length: rows * dim * 8, options: .storageModeShared)!
let rayLo = device.makeBuffer(bytes: raySlots.map(lo), length: (rays << log) * 8, options: .storageModeShared)!
let rayHi = device.makeBuffer(bytes: raySlots.map(hi), length: (rays << log) * 8, options: .storageModeShared)!
let outBuf = device.makeBuffer(length: rows * rays * 8, options: .storageModeShared)!
func run() {
    let cb = q.makeCommandBuffer()!
    let enc = cb.makeComputeCommandEncoder()!
    enc.setComputePipelineState(pso)
    enc.setBuffer(rowLo, offset: 0, index: 0)
    enc.setBuffer(rowHi, offset: 0, index: 1)
    enc.setBuffer(rayLo, offset: 0, index: 2)
    enc.setBuffer(rayHi, offset: 0, index: 3)
    enc.setBuffer(outBuf, offset: 0, index: 4)
    enc.dispatchThreads(MTLSize(width: rows, height: 1, depth: 1), threadsPerThreadgroup: MTLSize(width: 64, height: 1, depth: 1))
    enc.endEncoding()
    cb.commit()
    cb.waitUntilCompleted()
    if let e = cb.error {
        print("kernel error:", e)
        exit(1)
    }
}
run()
let out = outBuf.contents().bindMemory(to: Int64.self, capacity: rows * rays)
var bad = 0
for r in 0..<8 {
    for j in 0..<rays {
        var total: Int64 = 0
        for i in 0..<dim { total += rowVals[r * dim + i] * rayVals[j * dim + i] }
        let want: Int64 = total > 0 ? 1 : (total < 0 ? -1 : 0)
        if out[r * rays + j] != want { bad += 1 }
    }
}
print(bad == 0 ? "ROW_SIGNS_OK" : "ROW_SIGNS_BAD \(bad)")
for _ in 0..<2 { run() }
let t0 = CFAbsoluteTimeGetCurrent()
let reps = 5
for _ in 0..<reps { run() }
let dt = (CFAbsoluteTimeGetCurrent() - t0) / Double(reps)
let dots = Double(rows * rays)
print(String(format: "emitted row_signs on GPU: %.3f ms for %d rows x %d rays (%d dots) → %.2f ns per dot",
             dt * 1000, rows, rays, rows * rays, dt / dots * 1e9))
