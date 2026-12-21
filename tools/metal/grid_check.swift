// Run the emitted grid canonicaliser kernel on this Mac's GPU and compare it with the reference the
// Rust test wrote: `swiftc -O grid_check.swift -o grid_check && ./grid_check <dir>`.
import Foundation
import Metal

let dir = CommandLine.arguments.count > 1 ? CommandLine.arguments[1] : "/tmp"
guard let device = MTLCreateSystemDefaultDevice() else {
    print("no Metal device")
    exit(2)
}
let source = try String(contentsOfFile: dir + "/grid.metal", encoding: .utf8)
let data = try Data(contentsOf: URL(fileURLWithPath: dir + "/input.bin"))
let count = Int(data.withUnsafeBytes { $0.loadUnaligned(as: UInt32.self) })

func loadU64(_ data: Data, _ index: Int) -> UInt64 {
    let offset = 4 + index * 8
    return data.withUnsafeBytes { $0.loadUnaligned(fromByteOffset: offset, as: UInt64.self) }
}

let library: MTLLibrary
do {
    library = try device.makeLibrary(source: source, options: nil)
} catch {
    print("MSL compile failed:", error)
    exit(3)
}
guard let function = library.makeFunction(name: "grid_canonical") else {
    print("no grid_canonical function; functions:", library.functionNames)
    exit(4)
}
let pipeline = try device.makeComputePipelineState(function: function)
let queue = device.makeCommandQueue()!

let masksBuffer = device.makeBuffer(length: count * 32, options: .storageModeShared)!
let outBuffer = device.makeBuffer(length: count * 32, options: .storageModeShared)!
let masksPointer = masksBuffer.contents().bindMemory(to: UInt64.self, capacity: count * 4)
for index in 0..<(count * 4) {
    masksPointer[index] = loadU64(data, index)
}
let countValue = UInt32(count)
let countBuffer = device.makeBuffer(bytes: [countValue], length: 4, options: .storageModeShared)!

let commandBuffer = queue.makeCommandBuffer()!
let encoder = commandBuffer.makeComputeCommandEncoder()!
encoder.setComputePipelineState(pipeline)
encoder.setBuffer(masksBuffer, offset: 0, index: 0)
encoder.setBuffer(outBuffer, offset: 0, index: 1)
encoder.setBuffer(countBuffer, offset: 0, index: 2)
encoder.dispatchThreadgroups(
    MTLSize(width: count, height: 1, depth: 1),
    threadsPerThreadgroup: MTLSize(width: 256, height: 1, depth: 1))
encoder.endEncoding()
commandBuffer.commit()
commandBuffer.waitUntilCompleted()
if let error = commandBuffer.error {
    print("kernel failed:", error)
    exit(5)
}

let outPointer = outBuffer.contents().bindMemory(to: UInt64.self, capacity: count * 4)
let expectedBase = 4 + count * 32
var failures = 0
for mask in 0..<count {
    var mismatch = false
    for word in 0..<4 {
        let expected = data.withUnsafeBytes { (raw: UnsafeRawBufferPointer) -> UInt64 in
            raw.loadUnaligned(fromByteOffset: expectedBase + (mask * 4 + word) * 8, as: UInt64.self)
        }
        if outPointer[mask * 4 + word] != expected {
            mismatch = true
        }
    }
    if mismatch {
        failures += 1
        if failures <= 3 {
            print("mask \(mask) differs")
            for word in 0..<4 {
                let expected = data.withUnsafeBytes { (raw: UnsafeRawBufferPointer) -> UInt64 in
                    raw.loadUnaligned(fromByteOffset: expectedBase + (mask * 4 + word) * 8, as: UInt64.self)
                }
                print("  word \(word): gpu \(String(outPointer[mask * 4 + word], radix: 16)) expected \(String(expected, radix: 16))")
            }
        }
    }
}
if failures == 0 {
    print("METAL_GRID_OK: \(count) masks, GPU and CPU agree")
} else {
    print("METAL_GRID_FAIL: \(failures) of \(count) masks differ")
    exit(1)
}
