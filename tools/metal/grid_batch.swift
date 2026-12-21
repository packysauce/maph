// The batch runner behind `METAL_GRID_RUNNER`: canonicalise a file of masks on the GPU.
//
//   grid_batch <grid.metal> <request.bin> <response.bin>
//
// Request and response are the same shape: a `u32` count, then count x 4 `u64` little-endian.
// Build: `swiftc -O grid_batch.swift -o grid_batch`. Then set `METAL_GRID_RUNNER=/path/to/grid_batch` for a
// maph process (the walk batches one class's swing masks per dispatch); with no runner named the CPU path is
// used unchanged.
import Foundation
import Metal

let arguments = CommandLine.arguments
guard arguments.count == 4 else {
    FileHandle.standardError.write("usage: grid_batch <grid.metal> <request.bin> <response.bin>\n".data(using: .utf8)!)
    exit(64)
}
let metalPath = arguments[1]
let requestPath = arguments[2]
let responsePath = arguments[3]

guard let device = MTLCreateSystemDefaultDevice() else {
    FileHandle.standardError.write("no Metal device\n".data(using: .utf8)!)
    exit(2)
}
guard let source = try? String(contentsOfFile: metalPath, encoding: .utf8) else {
    FileHandle.standardError.write("cannot read \(metalPath)\n".data(using: .utf8)!)
    exit(3)
}
guard let request = try? Data(contentsOf: URL(fileURLWithPath: requestPath)), request.count >= 4 else {
    FileHandle.standardError.write("cannot read \(requestPath)\n".data(using: .utf8)!)
    exit(4)
}
let count = Int(request.withUnsafeBytes { $0.loadUnaligned(as: UInt32.self) })
guard request.count == 4 + count * 32 else {
    FileHandle.standardError.write("malformed request: \(request.count) bytes for \(count) masks\n".data(using: .utf8)!)
    exit(5)
}
let library: MTLLibrary
do {
    library = try device.makeLibrary(source: source, options: nil)
} catch {
    FileHandle.standardError.write("MSL compile failed: \(error)\n".data(using: .utf8)!)
    exit(6)
}
guard let function = library.makeFunction(name: "grid_canonical") else {
    FileHandle.standardError.write("no grid_canonical function\n".data(using: .utf8)!)
    exit(7)
}
let pipeline = try device.makeComputePipelineState(function: function)
let queue = device.makeCommandQueue()!
let masksBuffer = device.makeBuffer(length: count * 32, options: .storageModeShared)!
let outBuffer = device.makeBuffer(length: count * 32, options: .storageModeShared)!
request.withUnsafeBytes { raw in
    memcpy(masksBuffer.contents(), raw.baseAddress! + 4, count * 32)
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
    threadsPerThreadgroup: MTLSize(width: 128, height: 1, depth: 1))
encoder.endEncoding()
commandBuffer.commit()
commandBuffer.waitUntilCompleted()
if let error = commandBuffer.error {
    FileHandle.standardError.write("kernel failed: \(error)\n".data(using: .utf8)!)
    exit(8)
}
var response = Data()
withUnsafeBytes(of: countValue.littleEndian) { response.append(contentsOf: $0) }
response.append(Data(bytes: outBuffer.contents(), count: count * 32))
try response.write(to: URL(fileURLWithPath: responsePath))
