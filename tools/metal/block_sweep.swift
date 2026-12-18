// block_sweep: run a full DD sweep on the 32k-block Metal kernels (block_row_signs + block_pair_grid).
// usage: block_sweep <input> <output>
// input: "48 <live> <nrows>"; <nrows> rows of 48 signed decimals; <live> rays of 48 signed decimals + 4 hex mask words.
// output: "<count>"; <count> rays of 48 signed decimals + 4 hex mask words.
import Foundation
import Metal

let args = CommandLine.arguments
guard args.count == 3 else { print("usage: block_sweep in out"); exit(2) }
let text = try String(contentsOfFile: args[1], encoding: .utf8)
let lines = text.split(separator: "\n").map(String.init)
var cursor = 0
let header = lines[cursor].split(separator: " "); cursor += 1
let dim = Int(header[0])!
let live0 = Int(header[1])!, nrows = Int(header[2])!
let CAP = 32768
let WORDS = 4
guard let device = MTLCreateSystemDefaultDevice(), let q = device.makeCommandQueue() else { print("no metal"); exit(2) }
func lib(_ path: String) -> MTLLibrary {
    do { return try device.makeLibrary(source: try String(contentsOfFile: path, encoding: .utf8), options: nil) }
    catch { print("LIB ERROR \(path): \(error)"); exit(2) }
}
let signsLib = lib("/tmp/block_signs_\(dim).metal")
let pairLib = lib("/tmp/block_pair_grid_\(dim).metal")
let psoSigns = try device.makeComputePipelineState(function: signsLib.makeFunction(name: "block_row_signs")!)
let psoPairs = try device.makeComputePipelineState(function: pairLib.makeFunction(name: "block_pair_grid")!)

// ---- parse input ----
var rows: [[Int128]] = []
for _ in 0..<nrows {
    let v = lines[cursor].split(separator: " ").map { Int128($0)! }; cursor += 1
    rows.append(v.count == dim ? v : Array(v + [Int128](repeating: 0, count: dim - v.count)))
}
struct Ray { var lo: [UInt64]; var hi: [UInt64]; var mask: [UInt64] }
func toRay(_ line: String) -> Ray {
    let parts = line.split(separator: " ")
    let vals = parts[0..<dim].map { Int128($0)! }
    let m = parts[dim..<(dim + 4)].map { UInt64($0, radix: 16)! }
    return Ray(lo: vals.map { UInt64(truncatingIfNeeded: $0) },
               hi: vals.map { UInt64(truncatingIfNeeded: $0 >> 64) }, mask: Array(m))
}
func fromRay(_ r: Ray) -> String {
    var out: [String] = []
    for i in 0..<dim {
        let v = Int128(bitPattern: (UInt128(r.hi[i]) << 64) | UInt128(r.lo[i]))
        out.append(String(v))
    }
    for w in 0..<4 { out.append(String(r.mask[w], radix: 16)) }
    return out.joined(separator: " ")
}
var rays: [Ray] = []
for _ in 0..<live0 { rays.append(toRay(lines[cursor])); cursor += 1 }

// ---- buffers ----
let rowLoB = device.makeBuffer(length: dim * 8, options: .storageModeShared)!
let rowHiB = device.makeBuffer(length: dim * 8, options: .storageModeShared)!
let rayLoB = device.makeBuffer(length: CAP * dim * 8, options: .storageModeShared)!
let rayHiB = device.makeBuffer(length: CAP * dim * 8, options: .storageModeShared)!
let masksB = device.makeBuffer(length: CAP * WORDS * 8, options: .storageModeShared)!
let nextLoB = device.makeBuffer(length: CAP * dim * 8, options: .storageModeShared)!
let nextHiB = device.makeBuffer(length: CAP * dim * 8, options: .storageModeShared)!
let nextMasksB = device.makeBuffer(length: CAP * WORDS * 8, options: .storageModeShared)!
let posWB = device.makeBuffer(length: CAP / 8, options: .storageModeShared)! // bytes = (CAP/32)*4 = CAP/8
let negWB = device.makeBuffer(length: CAP / 8, options: .storageModeShared)!
let zeroWB = device.makeBuffer(length: CAP / 8, options: .storageModeShared)!
let posIB = device.makeBuffer(length: CAP * 4, options: .storageModeShared)!
let negIB = device.makeBuffer(length: CAP * 4, options: .storageModeShared)!
let zeroIB = device.makeBuffer(length: CAP * 4, options: .storageModeShared)!
let posCB = device.makeBuffer(length: 4, options: .storageModeShared)!
let negCB = device.makeBuffer(length: 4, options: .storageModeShared)!
let zeroCB = device.makeBuffer(length: 4, options: .storageModeShared)!
let outLoB = device.makeBuffer(length: CAP * dim * 8, options: .storageModeShared)!
let outHiB = device.makeBuffer(length: CAP * dim * 8, options: .storageModeShared)!
let outMasksB = device.makeBuffer(length: CAP * WORDS * 8, options: .storageModeShared)!
let outCountB = device.makeBuffer(length: 4, options: .storageModeShared)!

func upload(_ rays: [Ray]) {
    let lo = rayLoB.contents().bindMemory(to: UInt64.self, capacity: CAP * dim)
    let hi = rayHiB.contents().bindMemory(to: UInt64.self, capacity: CAP * dim)
    let mk = masksB.contents().bindMemory(to: UInt64.self, capacity: CAP * WORDS)
    for (i, r) in rays.enumerated() {
        for c in 0..<dim { lo[i * dim + c] = r.lo[c]; hi[i * dim + c] = r.hi[c] }
        for w in 0..<WORDS { mk[i * WORDS + w] = r.mask[w] }
    }
}
func run(_ pso: MTLComputePipelineState, _ buffers: [(MTLBuffer, Int)], _ count: Int) {
    guard count > 0 else { return }
    let cb = q.makeCommandBuffer()!
    let enc = cb.makeComputeCommandEncoder()!
    enc.setComputePipelineState(pso)
    for (b, idx) in buffers { enc.setBuffer(b, offset: 0, index: idx) }
    enc.dispatchThreads(MTLSize(width: count, height: 1, depth: 1),
                        threadsPerThreadgroup: MTLSize(width: min(64, max(count, 1)), height: 1, depth: 1))
    enc.endEncoding(); cb.commit(); cb.waitUntilCompleted()
    if let e = cb.error { print("kernel failed: \(e)"); exit(8) }
}

var live = live0
for (ri, row) in rows.enumerated() {
    // upload current state + row
    upload(rays)
    let rl = rowLoB.contents().bindMemory(to: UInt64.self, capacity: dim)
    let rh = rowHiB.contents().bindMemory(to: UInt64.self, capacity: dim)
    for c in 0..<dim { rl[c] = UInt64(truncatingIfNeeded: row[c]); rh[c] = UInt64(truncatingIfNeeded: row[c] >> 64) }
    // clear counters + bitsets
    memset(posCB.contents(), 0, 4); memset(negCB.contents(), 0, 4); memset(zeroCB.contents(), 0, 4)
    memset(posWB.contents(), 0, CAP / 8); memset(negWB.contents(), 0, CAP / 8); memset(zeroWB.contents(), 0, CAP / 8)
    var live32 = UInt32(live), idxCap = UInt32(CAP)
    let cb = q.makeCommandBuffer()!
    let e1 = cb.makeComputeCommandEncoder()!
    e1.setComputePipelineState(psoSigns)
    let signBufs: [(MTLBuffer, Int)] = [
        (rowLoB, 0), (rowHiB, 1), (rayLoB, 2), (rayHiB, 3),
        (posWB, 4), (negWB, 5), (zeroWB, 6),
        (posIB, 7), (negIB, 8), (zeroIB, 9),
        (posCB, 10), (negCB, 11), (zeroCB, 12)]
    for (b, i) in signBufs { e1.setBuffer(b, offset: 0, index: i) }
    e1.setBytes(&live32, length: 4, index: 13); e1.setBytes(&idxCap, length: 4, index: 14)
    e1.dispatchThreads(MTLSize(width: live, height: 1, depth: 1),
                       threadsPerThreadgroup: MTLSize(width: min(64, max(live, 1)), height: 1, depth: 1))
    e1.endEncoding(); cb.commit(); cb.waitUntilCompleted()
    if let e = cb.error { print("signs failed: \(e)"); exit(8) }
    let npos = Int(posCB.contents().load(as: UInt32.self))
    let nneg = Int(negCB.contents().load(as: UInt32.self))
    let nzero = Int(zeroCB.contents().load(as: UInt32.self))
    if ri < 3 || ri % 16 == 15 { print("row \(ri): live \(live) pos \(npos) neg \(nneg) zero \(nzero)") }
    // pair kernel
    memset(outCountB.contents(), 0, 4)
    var npos32 = UInt32(npos), nneg32 = UInt32(nneg), minShared = UInt32(dim - 2)
    var rowIdx32 = UInt32(ri), outCap = UInt32(CAP)
    let pairBufs: [(MTLBuffer, Int)] = [
        (rowLoB, 0), (rowHiB, 1), (rayLoB, 2), (rayHiB, 3), (masksB, 4),
        (posIB, 5), (negIB, 6), (outLoB, 7), (outHiB, 8), (outMasksB, 9), (outCountB, 10)]
    if npos > 0 && nneg > 0 {
        let total = npos * nneg
        // tile the pair grid if needed
        let tile = 1 << 20
        var base = 0
        while base < total {
            let chunk = min(tile, total - base)
            let cb2 = q.makeCommandBuffer()!
            let e2 = cb2.makeComputeCommandEncoder()!
            e2.setComputePipelineState(psoPairs)
            for (b, i) in pairBufs { e2.setBuffer(b, offset: 0, index: i) }
            // kernel uses tid directly for ip/iq; shift via pos/neg buffers: pass offset through base not supported,
            // so dispatch whole grid once when total fits; otherwise fail loudly.
            if base > 0 { print("pair grid too large to tile in this version"); exit(9) }
            e2.setBytes(&npos32, length: 4, index: 11); e2.setBytes(&nneg32, length: 4, index: 12)
            e2.setBytes(&live32, length: 4, index: 13); e2.setBytes(&minShared, length: 4, index: 14)
            e2.setBytes(&rowIdx32, length: 4, index: 15); e2.setBytes(&outCap, length: 4, index: 16)
            e2.dispatchThreads(MTLSize(width: chunk, height: 1, depth: 1),
                               threadsPerThreadgroup: MTLSize(width: min(64, max(chunk, 1)), height: 1, depth: 1))
            e2.endEncoding(); cb2.commit(); cb2.waitUntilCompleted()
            if let e = cb2.error { print("pairs failed: \(e)"); exit(8) }
            base += chunk
        }
    }
    let fresh = Int(outCountB.contents().load(as: UInt32.self))
    // host assembly
    var next: [Ray] = []
    var seen: [UInt64: [Int]] = [:]
    func hashRay(_ lo: [UInt64], _ hi: [UInt64]) -> UInt64 {
        var h: UInt64 = 0xcbf29ce484222325
        for x in lo { h = (h ^ x) &* 0x100000001b3 }
        for x in hi { h = (h ^ x) &* 0x100000001b3 }
        return h
    }
    func add(_ r: Ray) {
        let h = hashRay(r.lo, r.hi)
        for i in seen[h] ?? [] where next[i].lo == r.lo && next[i].hi == r.hi {
            for w in 0..<4 { next[i].mask[w] |= r.mask[w] }
            return
        }
        let slot = next.count
        next.append(r)
        seen[h, default: []].append(slot)
    }
    let loP = rayLoB.contents().bindMemory(to: UInt64.self, capacity: CAP * dim)
    let hiP = rayHiB.contents().bindMemory(to: UInt64.self, capacity: CAP * dim)
    let mkP = masksB.contents().bindMemory(to: UInt64.self, capacity: CAP * WORDS)
    for k in 0..<npos {
        let idx = Int(posIB.contents().bindMemory(to: UInt32.self, capacity: CAP)[k])
        var r = Ray(lo: (0..<dim).map { loP[idx * dim + $0] }, hi: (0..<dim).map { hiP[idx * dim + $0] },
                    mask: (0..<WORDS).map { mkP[idx * WORDS + $0] })
        add(r); _ = r
    }
    for k in 0..<nzero {
        let idx = Int(zeroIB.contents().bindMemory(to: UInt32.self, capacity: CAP)[k])
        var r = Ray(lo: (0..<dim).map { loP[idx * dim + $0] }, hi: (0..<dim).map { hiP[idx * dim + $0] },
                    mask: (0..<WORDS).map { mkP[idx * WORDS + $0] })
        r.mask[ri >> 6] |= 1 << UInt64(ri & 63)
        add(r)
    }
    let olo = outLoB.contents().bindMemory(to: UInt64.self, capacity: CAP * dim)
    let ohi = outHiB.contents().bindMemory(to: UInt64.self, capacity: CAP * dim)
    let omk = outMasksB.contents().bindMemory(to: UInt64.self, capacity: CAP * WORDS)
    for k in 0..<fresh {
        let r = Ray(lo: (0..<dim).map { olo[k * dim + $0] }, hi: (0..<dim).map { ohi[k * dim + $0] },
                    mask: (0..<WORDS).map { omk[k * WORDS + $0] })
        add(r)
    }
    if next.count > CAP { print("overflow CAP"); exit(7) }
    rays = next
    live = rays.count
    if ri < 3 || ri % 16 == 15 { print("  -> next live \(live) (fresh \(fresh))") }
}
var outText = "\(rays.count)\n"
for r in rays { outText += fromRay(r) + "\n" }
try outText.write(toFile: args[2], atomically: true, encoding: .utf8)
print("BLOCK_SWEEP_OK final \(rays.count)")
