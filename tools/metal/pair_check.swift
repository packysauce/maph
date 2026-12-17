// pair_check: the emitted `pair_ray` (dot two rays, combine dp·q − dq·p, gcd-normalise) on the GPU
// against oracle values written from the trusted Rust path (`PAIR_ORACLE=... cargo test pair_ray`).
// Run: swiftc -O pair_check.swift -o pair_check && ./pair_check <maph-binary> [oracle-dir]
import Foundation
import Metal
let maph = CommandLine.arguments.count > 1 ? CommandLine.arguments[1] : "maph"
let dir = CommandLine.arguments.count > 2 ? CommandLine.arguments[2] : "tools/metal"
func emit(_ node: String) -> String {
    let p = Process(); p.executableURL = URL(fileURLWithPath: maph); p.arguments = ["metal", "--node", node]
    let pipe = Pipe(); p.standardOutput = pipe; try! p.run()
    let t = String(data: pipe.fileHandleForReading.readDataToEndOfFile(), encoding: .utf8)!; p.waitUntilExit(); return t
}
let src = "#include <metal_stdlib>\nusing namespace metal;\n" + emit("pair_ray") + """

kernel void pk(device const ulong* row_lo [[buffer(0)]], device const ulong* row_hi [[buffer(1)]],
               device const ulong* flat_lo [[buffer(2)]], device const ulong* flat_hi [[buffer(3)]],
               device ulong* out_lo [[buffer(4)]], device ulong* out_hi [[buffer(5)]],
               uint t [[thread_position_in_grid]]) {
    ulong rl[49]; ulong rh[49]; ulong fl[128]; ulong fh[128]; ulong ol[49]; ulong oh[49];
    for (uint i = 0; i < 49; i++) { rl[i] = row_lo[i]; rh[i] = row_hi[i]; }
    for (uint i = 0; i < 128; i++) { fl[i] = flat_lo[i]; fh[i] = flat_hi[i]; }
    pair_ray(rl, rh, fl, fh, 0, 1, ol, oh);
    for (uint i = 0; i < 49; i++) { out_lo[i] = ol[i]; out_hi[i] = oh[i]; }
}
"""
let lines = try String(contentsOfFile: dir + "/pair_oracle.txt", encoding: .utf8).split(separator: "\n")
func vec(_ l: Substring) -> [Int64] { l.split(separator: " ").dropFirst().map { Int64($0)! } }
let row = vec(lines[0]), pRay = vec(lines[1]), qRay = vec(lines[2]), want = vec(lines[3])
let dim = 49, log = 6
func lo(_ v: Int64) -> UInt64 { UInt64(bitPattern: v) }
func hi(_ v: Int64) -> UInt64 { v < 0 ? UInt64.max : 0 }
var flatLo = [UInt64](repeating: 0, count: 128), flatHi = flatLo
for i in 0..<dim { flatLo[i] = lo(pRay[i]); flatHi[i] = hi(pRay[i]); flatLo[(1 << log) | i] = lo(qRay[i]); flatHi[(1 << log) | i] = hi(qRay[i]) }
func buf(_ a: [UInt64]) -> MTLBuffer { device.makeBuffer(bytes: a, length: a.count * 8, options: .storageModeShared)! }
let device = MTLCreateSystemDefaultDevice()!
let lib = try device.makeLibrary(source: src, options: nil)
let pso = try device.makeComputePipelineState(function: lib.makeFunction(name: "pk")!)
let q = device.makeCommandQueue()!
let oL = device.makeBuffer(length: dim * 8, options: .storageModeShared)!
let oH = device.makeBuffer(length: dim * 8, options: .storageModeShared)!
let cb = q.makeCommandBuffer()!; let enc = cb.makeComputeCommandEncoder()!
enc.setComputePipelineState(pso)
for (i, b) in [buf(row.map(lo)), buf(row.map(hi)), buf(flatLo), buf(flatHi), oL, oH].enumerated() { enc.setBuffer(b, offset: 0, index: i) }
enc.dispatchThreads(MTLSize(width: 1, height: 1, depth: 1), threadsPerThreadgroup: MTLSize(width: 1, height: 1, depth: 1))
enc.endEncoding(); cb.commit(); cb.waitUntilCompleted()
if let e = cb.error { print("kernel error:", e); exit(1) }
let rL = oL.contents().bindMemory(to: UInt64.self, capacity: dim)
let rH = oH.contents().bindMemory(to: UInt64.self, capacity: dim)
var bad = 0
for i in 0..<dim {
    let got = Int64(bitPattern: rL[i]) | (Int64(bitPattern: rH[i]) << 64)
    if rL[i] != lo(want[i]) || rH[i] != hi(want[i]) { bad += 1 }
    _ = got
}
print(bad == 0 ? "PAIR_OK" : "PAIR_BAD \(bad)")
