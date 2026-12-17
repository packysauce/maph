// adj_check: the emitted `adjacent_pair` predicate on the GPU against adj_oracle.txt (verdicts from the
// definition in Python). Run: swiftc -O adj_check.swift -o adj_check && ./adj_check <maph-binary> [oracle-dir]
import Foundation
import Metal
let maph = CommandLine.arguments.count > 1 ? CommandLine.arguments[1] : "maph"
let dir = CommandLine.arguments.count > 2 ? CommandLine.arguments[2] : "tools/metal"
func emit(_ node: String) -> String {
    let p = Process(); p.executableURL = URL(fileURLWithPath: maph); p.arguments = ["metal", "--node", node]
    let pipe = Pipe(); p.standardOutput = pipe; try! p.run()
    let t = String(data: pipe.fileHandleForReading.readDataToEndOfFile(), encoding: .utf8)!; p.waitUntilExit(); return t
}
let src = "#include <metal_stdlib>\nusing namespace metal;\n" + emit("adjacent_pair") + """

kernel void ak(device const ulong* masks [[buffer(0)]], device const ulong* off [[buffer(1)]],
               device const ulong* live [[buffer(2)]], device const ulong* p [[buffer(3)]],
               device const ulong* q [[buffer(4)]], device const ulong* mins [[buffer(5)]],
               device int* out [[buffer(6)]], uint t [[thread_position_in_grid]]) {
    ulong lm[256];
    ulong n = live[t] * 4;
    for (ulong i = 0; i < n; i++) { lm[i] = masks[off[t] + i]; }
    out[t] = adjacent_pair(lm, live[t], p[t], q[t], mins[t]);
}
"""
let lines = try String(contentsOfFile: dir + "/adj_oracle.txt", encoding: .utf8).split(separator: "\n")
var masks: [UInt64] = [], off: [UInt64] = [], live: [UInt64] = [], pv: [UInt64] = [], qv: [UInt64] = [], mins: [UInt64] = [], want: [Int32] = []
for line in lines {
    let f = line.split(separator: " ")
    guard f.first == "adj" else { continue }
    let minS = UInt64(f[1])!, lv = UInt64(f[2])!, pp = UInt64(f[3])!, qq = UInt64(f[4])!
    let flat = f.dropFirst(5).dropLast().map { UInt64($0)! }
    off.append(UInt64(masks.count)); live.append(lv); pv.append(pp); qv.append(qq); mins.append(minS)
    masks += flat
    want.append(Int32(f.last!)!)
}
let device = MTLCreateSystemDefaultDevice()!
let lib: MTLLibrary
do { lib = try device.makeLibrary(source: src, options: nil) } catch { print("LIB ERROR:", error); exit(2) }
let pso = try device.makeComputePipelineState(function: lib.makeFunction(name: "ak")!)
let q = device.makeCommandQueue()!
func buf(_ a: [UInt64]) -> MTLBuffer { device.makeBuffer(bytes: a, length: max(a.count, 1) * 8, options: .storageModeShared)! }
let outB = device.makeBuffer(length: want.count * 4, options: .storageModeShared)!
let cb = q.makeCommandBuffer()!; let enc = cb.makeComputeCommandEncoder()!
enc.setComputePipelineState(pso)
for (i, b) in [buf(masks), buf(off), buf(live), buf(pv), buf(qv), buf(mins)].enumerated() { enc.setBuffer(b, offset: 0, index: i) }
enc.setBuffer(outB, offset: 0, index: 6)
enc.dispatchThreads(MTLSize(width: want.count, height: 1, depth: 1), threadsPerThreadgroup: MTLSize(width: 64, height: 1, depth: 1))
enc.endEncoding(); cb.commit(); cb.waitUntilCompleted()
if let e = cb.error { print("kernel error:", e); exit(1) }
let outP = outB.contents().bindMemory(to: Int32.self, capacity: want.count)
var bad = 0
for i in 0..<want.count where outP[i] != want[i] { bad += 1 }
print(bad == 0 ? "ADJACENCY_OK" : "ADJACENCY_BAD \(bad)")
