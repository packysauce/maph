import Foundation
import Metal

let device = MTLCreateSystemDefaultDevice()!
let here = CommandLine.arguments.count > 1 ? CommandLine.arguments[1] : "."
let source = try String(contentsOfFile: here + "/imul_bench.metal", encoding: .utf8)
let lib = try device.makeLibrary(source: source, options: nil)
let limbsPso = try device.makeComputePipelineState(function: lib.makeFunction(name: "dots_limbs")!)
let modPso = try device.makeComputePipelineState(function: lib.makeFunction(name: "dots_mod")!)
let q = device.makeCommandQueue()!
let dim = 49
let n = 65536
var state: UInt64 = 0x9E3779B97F4A7C15
func next() -> Int64 {
    state = state &* 6364136223846793005 &+ 1442695040888963407
    return Int64(bitPattern: state >> 20) % 1_000_000
}
var row = [Int64](repeating: 0, count: dim)
for i in 0..<dim { row[i] = next() }
var vals = [Int64](repeating: 0, count: n * dim)
for i in 0..<(n * dim) { vals[i] = next() }
func pack(_ v: [Int64]) -> [UInt64] {
    var out = [UInt64](repeating: 0, count: v.count * 2)
    for (i, x) in v.enumerated() {
        out[2*i] = UInt64(bitPattern: x)
        out[2*i+1] = x < 0 ? UInt64.max : 0
    }
    return out
}
var rowP = pack(row)
let rayP = pack(vals)
let rowBuf = device.makeBuffer(bytes: rowP, length: rowP.count*8, options: .storageModeShared)!
let rayBuf = device.makeBuffer(bytes: rayP, length: rayP.count*8, options: .storageModeShared)!
let signBuf = device.makeBuffer(length: n*4, options: .storageModeShared)!
let modBuf = device.makeBuffer(length: n*16, options: .storageModeShared)!
var dimCopy = UInt32(dim)
let dimBuf = device.makeBuffer(bytes: &dimCopy, length: 4, options: .storageModeShared)!

func run(_ pso: MTLComputePipelineState, _ out: MTLBuffer) {
    let cb = q.makeCommandBuffer()!
    let enc = cb.makeComputeCommandEncoder()!
    enc.setComputePipelineState(pso)
    enc.setBuffer(rowBuf, offset: 0, index: 0)
    enc.setBuffer(rayBuf, offset: 0, index: 1)
    enc.setBuffer(out, offset: 0, index: 2)
    enc.setBuffer(dimBuf, offset: 0, index: 3)
    enc.dispatchThreads(MTLSize(width: n, height: 1, depth: 1), threadsPerThreadgroup: MTLSize(width: 256, height: 1, depth: 1))
    enc.endEncoding(); cb.commit(); cb.waitUntilCompleted()
    if let e = cb.error { print("kernel error:", e); exit(1) }
}
// correctness: reference sign in Swift for 64 rays
run(limbsPso, signBuf); run(modPso, modBuf)
let signs = signBuf.contents().bindMemory(to: Int32.self, capacity: n)
let residues = modBuf.contents().bindMemory(to: UInt32.self, capacity: n*4)
let ps: [UInt32] = [2147483647, 2147483629, 2147483587, 2147483579]
var bad = 0
for t in 0..<64 {
    var total: Int64 = 0
    for i in 0..<dim { total += row[i] * vals[t*dim + i] }
    let want: Int32 = total > 0 ? 1 : (total < 0 ? -1 : 0)
    if signs[t] != want { bad += 1; print("sign mismatch at", t, signs[t], want) }
    for k in 0..<4 {
        let r = ((total % Int64(ps[k])) + Int64(ps[k])) % Int64(ps[k])
        if residues[t*4 + k] != UInt32(r) { bad += 1; print("residue mismatch", t, k, residues[t*4+k], r) }
    }
}
print(bad == 0 ? "IMUL_CORRECT" : "IMUL_BAD \(bad)")

func time(_ pso: MTLComputePipelineState, _ out: MTLBuffer, _ label: String) {
    for _ in 0..<2 { run(pso, out) }
    let t0 = CFAbsoluteTimeGetCurrent()
    let reps = 5
    for _ in 0..<reps { run(pso, out) }
    let dt = (CFAbsoluteTimeGetCurrent() - t0) / Double(reps)
    let dots = Double(n)
    print(String(format: "%@: %.3f ms for %d dots of dim %d → %.2f ns per dot, %.1f G dot-entries/s", label, dt * 1000, n, dim, dt / dots * 1e9, dots * Double(dim) / dt / 1e9))
}
time(limbsPso, signBuf, "two-limb i128")
time(modPso, modBuf, "4 primes (31-bit)")
