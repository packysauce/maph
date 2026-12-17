// The resident runner behind `METAL_GRID_DAEMON`: canonicalise masks on the GPU without re-spawning.
//
//   grid_daemon <grid.metal>
//
// The MSL library and pipeline are built once at start-up. The protocol is a stream of batches on stdin:
// a `u32` count, then count x 4 `u64` little-endian. Each batch is answered on stdout in the same shape
// (the answer is written and flushed before the next request is read), so the process lives as long as its
// parent and pays the MSL compile once per maph process instead of once per class.
// Build: `swiftc -O grid_daemon.swift -o grid_daemon`. Then set `METAL_GRID_DAEMON=/path/to/grid_daemon`.
import Foundation
import Metal

let arguments = CommandLine.arguments
guard arguments.count == 2 else {
    FileHandle.standardError.write("usage: grid_daemon <grid.metal>\n".data(using: .utf8)!)
    exit(64)
}
guard let device = MTLCreateSystemDefaultDevice() else {
    FileHandle.standardError.write("no Metal device\n".data(using: .utf8)!)
    exit(2)
}
guard let source = try? String(contentsOfFile: arguments[1], encoding: .utf8) else {
    FileHandle.standardError.write("cannot read \(arguments[1])\n".data(using: .utf8)!)
    exit(3)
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
guard let pipeline = try? device.makeComputePipelineState(function: function) else {
    FileHandle.standardError.write("pipeline failed\n".data(using: .utf8)!)
    exit(7)
}
guard let queue = device.makeCommandQueue() else {
    FileHandle.standardError.write("no command queue\n".data(using: .utf8)!)
    exit(7)
}

let input = FileHandle.standardInput
let output = FileHandle.standardOutput

func readExactly(_ count: Int) -> Data? {
    var data = Data()
    while data.count < count {
        let chunk = input.readData(ofLength: count - data.count)
        if chunk.isEmpty {
            return nil
        }
        data.append(chunk)
    }
    return data
}

while true {
    guard let head = readExactly(4) else { break }
    let count = Int(head.withUnsafeBytes { $0.loadUnaligned(as: UInt32.self) })
    guard count > 0 else {
        output.write(head)
        continue
    }
    guard let body = readExactly(count * 32) else { break }
    guard let masksBuffer = device.makeBuffer(length: count * 32, options: .storageModeShared),
          let outBuffer = device.makeBuffer(length: count * 32, options: .storageModeShared)
    else {
        FileHandle.standardError.write("buffer allocation failed\n".data(using: .utf8)!)
        exit(9)
    }
    body.withUnsafeBytes { raw in
        memcpy(masksBuffer.contents(), raw.baseAddress!, count * 32)
    }
    var countValue = UInt32(count)
    guard let countBuffer = device.makeBuffer(bytes: &countValue, length: 4, options: .storageModeShared) else {
        exit(9)
    }
    guard let commandBuffer = queue.makeCommandBuffer(),
          let encoder = commandBuffer.makeComputeCommandEncoder()
    else {
        FileHandle.standardError.write("encoder failed\n".data(using: .utf8)!)
        exit(9)
    }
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
    output.write(response)
}
