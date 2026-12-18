// block_check: run the emitted 32k block sign-split and pair-grid Metal kernels on a tiny 48-D case.
import Foundation
import Metal

guard let device = MTLCreateSystemDefaultDevice(), let q = device.makeCommandQueue() else {
    print("no metal device"); exit(2)
}
func lib(_ path: String) -> MTLLibrary {
    let src = try! String(contentsOfFile: path, encoding: .utf8)
    do { return try device.makeLibrary(source: src, options: nil) }
    catch { print("LIB ERROR \(path): \(error)"); exit(2) }
}
let signsLib = lib("/tmp/block_signs.metal")
let pairLib = lib("/tmp/block_pair_grid.metal")
let psoSigns = try device.makeComputePipelineState(function: signsLib.makeFunction(name: "block_row_signs")!)
let psoPairs = try device.makeComputePipelineState(function: pairLib.makeFunction(name: "block_pair_grid")!)
let DIM = 48
// row = e0; rays: 0 = e0 (+), 1 = -e0 + e1 (negative), live=2
var rowLo = [UInt64](repeating: 0, count: DIM), rowHi = rowLo
rowLo[0] = 1
var raysLo = [UInt64](repeating: 0, count: 2 * DIM), raysHi = raysLo
raysLo[0 * DIM + 0] = 1
raysLo[1 * DIM + 0] = UInt64(bitPattern: Int64(-1))  // low limb of -1 is all ones in i128 two's complement? use Int128
// Use two's complement limbs for -1 in i128: lo = ~0, hi = ~0
raysLo[1 * DIM + 0] = UInt64.max
raysHi[1 * DIM + 0] = UInt64.max
raysLo[1 * DIM + 1] = 1
var masks = [UInt64](repeating: 0, count: 2 * 4)
// shared zero set bits 0..45 for both rays
for w in 0..<4 {
    let bits = w < 2 ? UInt64.max : (w == 2 ? 0x3FFF : 0)  // bits 0..45: w0,w1 all, w2 bits0..13 = 0x3FFF
    masks[0 * 4 + w] = bits
    masks[1 * 4 + w] = bits
}

// --- sign split ---
let wordsN = 1
let bufRowLo = device.makeBuffer(bytes: rowLo, length: DIM * 8)!
let bufRowHi = device.makeBuffer(bytes: rowHi, length: DIM * 8)!
let bufRayLo = device.makeBuffer(bytes: raysLo, length: 2 * DIM * 8)!
let bufRayHi = device.makeBuffer(bytes: raysHi, length: 2 * DIM * 8)!
let bufPosW = device.makeBuffer(length: wordsN * 4)!
let bufNegW = device.makeBuffer(length: wordsN * 4)!
let bufZeroW = device.makeBuffer(length: wordsN * 4)!
let bufPosI = device.makeBuffer(length: 8 * 4)!
let bufNegI = device.makeBuffer(length: 8 * 4)!
let bufZeroI = device.makeBuffer(length: 8 * 4)!
let bufPC = device.makeBuffer(length: 4)!, bufNC = device.makeBuffer(length: 4)!, bufZC = device.makeBuffer(length: 4)!
memset(bufPosW.contents(), 0, wordsN * 4); memset(bufNegW.contents(), 0, wordsN * 4); memset(bufZeroW.contents(), 0, wordsN * 4)
memset(bufPC.contents(), 0, 4); memset(bufNC.contents(), 0, 4); memset(bufZC.contents(), 0, 4)
var live: UInt32 = 2, idxCap: UInt32 = 8
let cb = q.makeCommandBuffer()!
let enc = cb.makeComputeCommandEncoder()!
enc.setComputePipelineState(psoSigns)
enc.setBuffer(bufRowLo, offset: 0, index: 0); enc.setBuffer(bufRowHi, offset: 0, index: 1)
enc.setBuffer(bufRayLo, offset: 0, index: 2); enc.setBuffer(bufRayHi, offset: 0, index: 3)
enc.setBuffer(bufPosW, offset: 0, index: 4); enc.setBuffer(bufNegW, offset: 0, index: 5); enc.setBuffer(bufZeroW, offset: 0, index: 6)
enc.setBuffer(bufPosI, offset: 0, index: 7); enc.setBuffer(bufNegI, offset: 0, index: 8); enc.setBuffer(bufZeroI, offset: 0, index: 9)
enc.setBuffer(bufPC, offset: 0, index: 10); enc.setBuffer(bufNC, offset: 0, index: 11); enc.setBuffer(bufZC, offset: 0, index: 12)
enc.setBytes(&live, length: 4, index: 13); enc.setBytes(&idxCap, length: 4, index: 14)
enc.dispatchThreads(MTLSize(width: Int(live), height: 1, depth: 1), threadsPerThreadgroup: MTLSize(width: 32, height: 1, depth: 1))
enc.endEncoding(); cb.commit(); cb.waitUntilCompleted()
let posCount = bufPC.contents().load(as: UInt32.self)
let negCount = bufNC.contents().load(as: UInt32.self)
let zeroCount = bufZC.contents().load(as: UInt32.self)
let posW = bufPosW.contents().load(as: UInt32.self)
let negW = bufNegW.contents().load(as: UInt32.self)
print("signs: pos \(posCount) (word \(posW)), neg \(negCount) (word \(negW)), zero \(zeroCount)")
if posCount != 1 || negCount != 1 || zeroCount != 0 || posW != 1 || negW != 2 { print("SIGN_FAIL"); exit(1) }

// --- pair grid ---
let bufMasks = device.makeBuffer(bytes: masks, length: masks.count * 8)!
var posIdx: [UInt32] = [0], negIdx: [UInt32] = [1]
let bufPosIdx = device.makeBuffer(bytes: posIdx, length: 4)!
let bufNegIdx = device.makeBuffer(bytes: negIdx, length: 4)!
let bufOutLo = device.makeBuffer(length: 8 * DIM * 8)!
let bufOutHi = device.makeBuffer(length: 8 * DIM * 8)!
let bufOutMasks = device.makeBuffer(length: 8 * 4 * 8)!
let bufOutCount = device.makeBuffer(length: 4)!
memset(bufOutCount.contents(), 0, 4)
var npos: UInt32 = 1, nneg: UInt32 = 1, minShared: UInt32 = 46, rowIndex: UInt32 = 46, outCap: UInt32 = 8
let cb2 = q.makeCommandBuffer()!
let enc2 = cb2.makeComputeCommandEncoder()!
enc2.setComputePipelineState(psoPairs)
enc2.setBuffer(bufRowLo, offset: 0, index: 0); enc2.setBuffer(bufRowHi, offset: 0, index: 1)
enc2.setBuffer(bufRayLo, offset: 0, index: 2); enc2.setBuffer(bufRayHi, offset: 0, index: 3)
enc2.setBuffer(bufMasks, offset: 0, index: 4)
enc2.setBuffer(bufPosIdx, offset: 0, index: 5); enc2.setBuffer(bufNegIdx, offset: 0, index: 6)
enc2.setBuffer(bufOutLo, offset: 0, index: 7); enc2.setBuffer(bufOutHi, offset: 0, index: 8)
enc2.setBuffer(bufOutMasks, offset: 0, index: 9); enc2.setBuffer(bufOutCount, offset: 0, index: 10)
enc2.setBytes(&npos, length: 4, index: 11); enc2.setBytes(&nneg, length: 4, index: 12)
enc2.setBytes(&live, length: 4, index: 13); enc2.setBytes(&minShared, length: 4, index: 14)
enc2.setBytes(&rowIndex, length: 4, index: 15); enc2.setBytes(&outCap, length: 4, index: 16)
var pairBase: UInt32 = 0
enc2.setBytes(&pairBase, length: 4, index: 17)
enc2.dispatchThreads(MTLSize(width: 1, height: 1, depth: 1), threadsPerThreadgroup: MTLSize(width: 32, height: 1, depth: 1))
enc2.endEncoding(); cb2.commit(); cb2.waitUntilCompleted()
let outCount = bufOutCount.contents().load(as: UInt32.self)
print("pairs: out_count \(outCount)")
if outCount != 1 { print("PAIR_FAIL count"); exit(1) }
let lo0 = bufOutLo.contents().bindMemory(to: UInt64.self, capacity: DIM)
let hi0 = bufOutHi.contents().bindMemory(to: UInt64.self, capacity: DIM)
print("fresh[0] lo=\(lo0[0]) hi=\(hi0[0]); fresh[1] lo=\(lo0[1]) hi=\(hi0[1])")
// fresh = (0,1,0,...) expected
if lo0[0] != 0 || hi0[0] != 0 || lo0[1] != 1 || hi0[1] != 0 { print("PAIR_FAIL value"); exit(1) }
let m0 = bufOutMasks.contents().bindMemory(to: UInt64.self, capacity: 16)
if (m0[0] >> 46) & 1 != 1 { print("PAIR_FAIL row bit"); exit(1) }
// --- host row assembly: carry pos/zero with row bit on zeros, add the fresh rays, dedupe ---
struct Ray { var lo: [UInt64]; var hi: [UInt64]; var mask: [UInt64] }
var next: [Ray] = []
let rayLoAll = bufRayLo.contents().bindMemory(to: UInt64.self, capacity: 2 * DIM)
let rayHiAll = bufRayHi.contents().bindMemory(to: UInt64.self, capacity: 2 * DIM)
let maskAll = bufMasks.contents().bindMemory(to: UInt64.self, capacity: 8)
func addRay(_ lo: [UInt64], _ hi: [UInt64], _ mask: [UInt64]) {
    for i in 0..<next.count where next[i].lo == lo && next[i].hi == hi {
        for w in 0..<4 { next[i].mask[w] |= mask[w] }
        return
    }
    next.append(Ray(lo: lo, hi: hi, mask: mask))
}
for k in 0..<Int(posCount) {
    let idx = Int(bufPosI.contents().bindMemory(to: UInt32.self, capacity: 8)[k])
    let lo = (0..<DIM).map { rayLoAll[idx * DIM + $0] }
    let hi = (0..<DIM).map { rayHiAll[idx * DIM + $0] }
    addRay(lo, hi, (0..<4).map { maskAll[idx * 4 + $0] })
}
for k in 0..<Int(zeroCount) {
    let idx = Int(bufZeroI.contents().bindMemory(to: UInt32.self, capacity: 8)[k])
    let lo = (0..<DIM).map { rayLoAll[idx * DIM + $0] }
    let hi = (0..<DIM).map { rayHiAll[idx * DIM + $0] }
    var mk = (0..<4).map { maskAll[idx * 4 + $0] }
    mk[Int(rowIndex) >> 6] |= 1 << UInt64(Int(rowIndex) & 63)
    addRay(lo, hi, mk)
}
for k in 0..<Int(outCount) {
    let lo = (0..<DIM).map { lo0[k * DIM + $0] }
    let hi = (0..<DIM).map { hi0[k * DIM + $0] }
    addRay(lo, hi, (0..<4).map { m0[k * 4 + $0] })
}
print("row step: next rays \(next.count)")
if next.count != 2 { print("ROW_FAIL count"); exit(1) }
if next[0].lo[0] != 1 || next[0].mask[0] != masks[0] { print("ROW_FAIL carried"); exit(1) }
if next[1].lo[1] != 1 || (next[1].mask[0] >> 46) & 1 != 1 { print("ROW_FAIL fresh"); exit(1) }
print("BLOCK_METAL_OK")
