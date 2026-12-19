import Foundation
func say(_ m: String) { FileHandle.standardError.write((m + "\n").data(using: .utf8)!) }
say("Z: start")
// oracle_check: the emitted limb kernels (gcd128, divide128, normalise_ray) on the GPU against oracle.txt —
// inputs and expected values computed once in Python big integers, not a second implementation.
// Run: swiftc -O oracle_check.swift -o oracle_check && ./oracle_check <path-to-maph-binary> [oracle-dir]
import Foundation
import Metal
let maph = CommandLine.arguments.count > 1 ? CommandLine.arguments[1] : "maph"
let dir = CommandLine.arguments.count > 2 ? CommandLine.arguments[2] : "tools/metal"
let p = Process(); p.executableURL = URL(fileURLWithPath: maph); p.arguments = ["metal", "--node", "normalise_ray"]
let pipe = Pipe(); p.standardOutput = pipe; try! p.run()
let emitted = String(data: pipe.fileHandleForReading.readDataToEndOfFile(), encoding: .utf8)!; p.waitUntilExit()
say("A: emitted \(emitted.count)")
let wrappers = """

kernel void gk(device const ulong* a [[buffer(0)]], device const ulong* b [[buffer(1)]], device ulong* out [[buffer(2)]], uint t [[thread_position_in_grid]]) {
    ulong r[2];
    gcd128(a[t*2], a[t*2+1], b[t*2], b[t*2+1], r);
    out[t*2] = r[0]; out[t*2+1] = r[1];
}
kernel void dk(device const ulong* n [[buffer(0)]], device const ulong* d [[buffer(1)]], device ulong* out [[buffer(2)]], uint t [[thread_position_in_grid]]) {
    ulong r[2];
    divide128(n[t*2], n[t*2+1], d[t*2], d[t*2+1], r);
    out[t*2] = r[0]; out[t*2+1] = r[1];
}
kernel void nk(device ulong* lo [[buffer(0)]], device ulong* hi [[buffer(1)]], uint t [[thread_position_in_grid]]) {
    ulong lo2[49]; ulong hi2[49];
    for (uint i = 0; i < 49; i++) { lo2[i] = lo[t * 49 + i]; hi2[i] = hi[t * 49 + i]; }
    normalise_ray(lo2, hi2);
    for (uint i = 0; i < 49; i++) { lo[t * 49 + i] = lo2[i]; hi[t * 49 + i] = hi2[i]; }
}
"""
let device = MTLCreateSystemDefaultDevice()!
let sourceText = "#include <metal_stdlib>\nusing namespace metal;\n" + emitted + wrappers
let lib: MTLLibrary
do { lib = try device.makeLibrary(source: sourceText, options: nil) } catch { print("LIB ERROR:", error); exit(2) }
let q = device.makeCommandQueue()!
say("B: lib ok")
let lines = try String(contentsOfFile: dir + "/oracle.txt", encoding: .utf8).split(separator: "\n")
say("C: lines \(lines.count)")
var gcdA: [UInt64] = [], gcdB: [UInt64] = [], gcdW: [UInt64] = []
var divN: [UInt64] = [], divD: [UInt64] = [], divW: [UInt64] = []
var normIn: [(UInt64, UInt64)] = [], normW: [UInt64] = []
for line in lines {
    let f = line.split(separator: " ")
    if f[0] == "gcd" {
        let v = f.dropFirst().map { UInt64($0)! }
        gcdA += [v[0], v[1]]; gcdB += [v[2], v[3]]; gcdW.append(v[4])
    } else if f[0] == "div" {
        let v = f.dropFirst().map { UInt64($0)! }
        divN += [v[0], v[1]]; divD += [v[2], v[3]]; divW += [v[4], v[5]]
    } else if f[0] == "norm" {
        let parts = line.split(separator: "|")
        let ins = parts[0].split(separator: " ").dropFirst().map { Int64($0)! }
        let outs = parts[1].split(separator: " ").map { Int64($0)! }
        for v in ins { normIn.append((UInt64(bitPattern: v), v < 0 ? UInt64.max : 0)) }
        for v in outs { normW.append(UInt64(bitPattern: v)) }
    }
}
func run(_ name: String, _ buffers: [MTLBuffer], _ threads: Int) {
    say("run \(name) \(threads)")
    let pso = try! device.makeComputePipelineState(function: lib.makeFunction(name: name)!)
    let cb = q.makeCommandBuffer()!; let enc = cb.makeComputeCommandEncoder()!
    enc.setComputePipelineState(pso)
    for (i, b) in buffers.enumerated() { enc.setBuffer(b, offset: 0, index: i) }
    enc.dispatchThreads(MTLSize(width: threads, height: 1, depth: 1), threadsPerThreadgroup: MTLSize(width: 64, height: 1, depth: 1))
    enc.endEncoding(); cb.commit(); cb.waitUntilCompleted()
    if let e = cb.error { print("kernel error:", e); exit(1) }
}
func buf(_ a: [UInt64]) -> MTLBuffer { device.makeBuffer(bytes: a, length: a.count * 8, options: .storageModeShared)! }
var bad = 0
var bG = 0, bD = 0, bN = 0
// gcd
let gCount = gcdW.count
let gOut = device.makeBuffer(length: gCount * 16, options: .storageModeShared)!
run("gk", [buf(gcdA), buf(gcdB), gOut], gCount)
let gR = gOut.contents().bindMemory(to: UInt64.self, capacity: gCount * 2)
for i in 0..<gCount where gR[i*2] != gcdW[i] || gR[i*2+1] != 0 { bG += 1 }
// divide
let dCount = divW.count / 2
let dOut = device.makeBuffer(length: dCount * 16, options: .storageModeShared)!
run("dk", [buf(divN), buf(divD), dOut], dCount)
let dR = dOut.contents().bindMemory(to: UInt64.self, capacity: dCount * 2)
for i in 0..<dCount where dR[i*2] != divW[i*2] || dR[i*2+1] != divW[i*2+1] { bD += 1 }
// normalise: threads write in place in 4 rays of 49
let nCount = normW.count / 49
let nLo = device.makeBuffer(length: nCount * 49 * 8, options: .storageModeShared)!
let nHi = device.makeBuffer(length: nCount * 49 * 8, options: .storageModeShared)!
let loP = nLo.contents().bindMemory(to: UInt64.self, capacity: nCount * 49)
let hiP = nHi.contents().bindMemory(to: UInt64.self, capacity: nCount * 49)
for (i, e) in normIn.enumerated() { loP[i] = e.0; hiP[i] = e.1 }
run("nk", [nLo, nHi], nCount)
for i in 0..<(nCount * 49) where loP[i] != normW[i] || hiP[i] != (Int64(bitPattern: normW[i]) < 0 ? UInt64.max : 0) { bN += 1 }
say("D: g=\(bG) d=\(bD) n=\(bN)")
say("first div: got \(dR[0]) \(dR[1]) want \(divW[0]) \(divW[1])")
say("first norm: got \(loP[0]) \(hiP[0]) want \(normW[0])")
bad = bG + bD + bN
print(bad == 0 ? "ORACLE_OK" : "ORACLE_BAD \(bad)")
