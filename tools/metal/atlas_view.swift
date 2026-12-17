// The live mask atlas: every mask in a 4096x4096 texture, one 16x16 tile each, drawn in a window.
//
//   atlas_view <masks.bin>
//
// The file is the batch protocol (u32 count, then count x 4 u64 little-endian) — the same shape the GPU
// runners use. Const generic shape: TILE = 16, COLS = 256, SIZE = 4096, so the atlas holds 65,536 tiles.
// A compute kernel expands the mask buffer into an rgba8Uint texture (bit = cream, unset = dark); a render
// pass draws that texture full screen. Build: `swiftc -O atlas_view.swift -o atlas_view`.
import AppKit
import Metal
import MetalKit

let TILE = 16
let COLS = 256
let SIZE = TILE * COLS

let msl = """
#include <metal_stdlib>
using namespace metal;
constant uint TILE = 16;
constant uint COLS = 256;

kernel void expand(device const ulong* masks [[buffer(0)]],
                   constant uint& count [[buffer(1)]],
                   texture2d<uint, access::write> out [[texture(0)]],
                   uint2 gid [[thread_position_in_grid]]) {
    uint tx = gid.x / TILE, ty = gid.y / TILE;
    uint idx = ty * COLS + tx;
    uint lx = gid.x % TILE, ly = gid.y % TILE;
    uint on = 0;
    if (idx < count) {
        uint bit = ly * TILE + lx;
        ulong w = masks[ulong(idx) * 4 + (bit >> 6)];
        on = uint((w >> (bit & 63)) & 1);
    }
    uint r = on * 240 + (1 - on) * 40;
    uint g = on * 240 + (1 - on) * 40;
    uint b = on * 161 + (1 - on) * 46;
    out.write(uint4(r, g, b, 255), gid);
}

struct VOut {
    float4 pos [[position]];
    float2 uv;
};

vertex VOut vs(uint vid [[vertex_id]]) {
    float2 p = float2(float((vid << 1) & 2), float((vid & 2)));
    VOut o;
    o.pos = float4(p.x * 2.0 - 1.0, 1.0 - p.y * 2.0, 0.0, 1.0);
    o.uv = p;
    return o;
}

fragment float4 fs(VOut in [[stage_in]], texture2d<uint> atlas [[texture(0)]]) {
    float2 size = float2(float(atlas.get_width()), float(atlas.get_height()));
    uint2 c = uint2(clamp(in.uv * size, float2(0.0), size - 1.0));
    uint4 v = atlas.read(c);
    return float4(float(v.x) / 255.0, float(v.y) / 255.0, float(v.z) / 255.0, 1.0);
}
"""

final class Renderer: NSObject, MTKViewDelegate {
    let device: MTLDevice
    let queue: MTLCommandQueue
    let computePipeline: MTLComputePipelineState
    let renderPipeline: MTLRenderPipelineState
    let masksBuffer: MTLBuffer
    let atlas: MTLTexture
    let count: UInt32
    var expanded = false

    init?(masksPath: String) {
        guard let device = MTLCreateSystemDefaultDevice(),
              let queue = device.makeCommandQueue()
        else { return nil }
        guard let data = try? Data(contentsOf: URL(fileURLWithPath: masksPath)), data.count >= 4 else {
            FileHandle.standardError.write("cannot read \(masksPath)\n".data(using: .utf8)!)
            return nil
        }
        let count = Int(data.prefix(4).withUnsafeBytes { $0.loadUnaligned(as: UInt32.self) })
        guard data.count >= 4 + count * 32 else {
            FileHandle.standardError.write("malformed mask file\n".data(using: .utf8)!)
            return nil
        }
        guard let library = try? device.makeLibrary(source: msl, options: nil),
              let expandFn = library.makeFunction(name: "expand"),
              let vsFn = library.makeFunction(name: "vs"),
              let fsFn = library.makeFunction(name: "fs")
        else {
            FileHandle.standardError.write("MSL compile failed\n".data(using: .utf8)!)
            return nil
        }
        guard let computePipeline = try? device.makeComputePipelineState(function: expandFn) else { return nil }
        let desc = MTLRenderPipelineDescriptor()
        desc.vertexFunction = vsFn
        desc.fragmentFunction = fsFn
        desc.colorAttachments[0].pixelFormat = .bgra8Unorm
        guard let renderPipeline = try? device.makeRenderPipelineState(descriptor: desc) else { return nil }
        let total = count * 32
        guard let masksBuffer = device.makeBuffer(length: max(total, 32), options: .storageModeShared) else {
            return nil
        }
        if total > 0 {
            data.withUnsafeBytes { raw in
                memcpy(masksBuffer.contents(), raw.baseAddress! + 4, total)
            }
        }
        let texDesc = MTLTextureDescriptor.texture2DDescriptor(
            pixelFormat: .rgba8Uint, width: SIZE, height: SIZE, mipmapped: false)
        texDesc.usage = [.shaderRead, .shaderWrite]
        texDesc.storageMode = .shared
        guard let atlas = device.makeTexture(descriptor: texDesc) else { return nil }
        self.device = device
        self.queue = queue
        self.computePipeline = computePipeline
        self.renderPipeline = renderPipeline
        self.masksBuffer = masksBuffer
        self.atlas = atlas
        self.count = UInt32(min(count, COLS * COLS))
    }

    func expandAtlas(in commandBuffer: MTLCommandBuffer) {
        guard let encoder = commandBuffer.makeComputeCommandEncoder() else { return }
        var n = count
        let countBuffer = device.makeBuffer(bytes: &n, length: 4, options: .storageModeShared)!
        encoder.setComputePipelineState(computePipeline)
        encoder.setBuffer(masksBuffer, offset: 0, index: 0)
        encoder.setBuffer(countBuffer, offset: 0, index: 1)
        encoder.setTexture(atlas, index: 0)
        encoder.dispatchThreadgroups(
            MTLSize(width: COLS, height: COLS, depth: 1),
            threadsPerThreadgroup: MTLSize(width: TILE, height: TILE, depth: 1))
        encoder.endEncoding()
    }

    func mtkView(_ view: MTKView, drawableSizeWillChange size: CGSize) {}

    func draw(in view: MTKView) {
        guard let drawable = view.currentDrawable,
              let pass = view.currentRenderPassDescriptor,
              let commandBuffer = queue.makeCommandBuffer()
        else { return }
        if !expanded {
            expandAtlas(in: commandBuffer)
            expanded = true
        }
        guard let encoder = commandBuffer.makeRenderCommandEncoder(descriptor: pass) else { return }
        encoder.setRenderPipelineState(renderPipeline)
        encoder.setFragmentTexture(atlas, index: 0)
        encoder.drawPrimitives(type: .triangle, vertexStart: 0, vertexCount: 3)
        encoder.endEncoding()
        commandBuffer.present(drawable)
        commandBuffer.commit()
    }
}

let args = CommandLine.arguments
guard args.count == 2 || (args.count == 4 && args[1] == "--png") else {
    FileHandle.standardError.write("usage: atlas_view <masks.bin>  |  atlas_view --png <masks.bin> <out.png>\n".data(using: .utf8)!)
    exit(64)
}
let masksPath = args[1] == "--png" ? args[2] : args[1]
guard let renderer = Renderer(masksPath: masksPath) else {
    FileHandle.standardError.write("renderer setup failed\n".data(using: .utf8)!)
    exit(2)
}
if args.count == 4 && args[1] == "--png" {
    // Offscreen check: expand the atlas, read the texture back, write a PNG.
    let commandBuffer = renderer.queue.makeCommandBuffer()!
    renderer.expandAtlas(in: commandBuffer)
    let byteCount = SIZE * SIZE * 4
    let readback = renderer.device.makeBuffer(length: byteCount, options: .storageModeShared)!
    let blit = commandBuffer.makeBlitCommandEncoder()!
    blit.copy(from: renderer.atlas, sourceSlice: 0, sourceLevel: 0, sourceOrigin: MTLOrigin(x: 0, y: 0, z: 0),
              sourceSize: MTLSize(width: SIZE, height: SIZE, depth: 1),
              to: readback, destinationOffset: 0, destinationBytesPerRow: SIZE * 4, destinationBytesPerImage: byteCount)
    blit.endEncoding()
    commandBuffer.commit()
    commandBuffer.waitUntilCompleted()
    let rep = NSBitmapImageRep(
        bitmapDataPlanes: nil, pixelsWide: SIZE, pixelsHigh: SIZE, bitsPerSample: 8, samplesPerPixel: 4,
        hasAlpha: true, isPlanar: false, colorSpaceName: .deviceRGB, bytesPerRow: SIZE * 4, bitsPerPixel: 32)!
    memcpy(rep.bitmapData!, readback.contents(), byteCount)
    let png = rep.representation(using: .png, properties: [:])!
    try! png.write(to: URL(fileURLWithPath: args[3]))
    print("wrote \(args[3])")
    exit(0)
}
let app = NSApplication.shared
app.setActivationPolicy(.regular)
let window = NSWindow(
    contentRect: NSRect(x: 80, y: 80, width: 900, height: 900),
    styleMask: [.titled, .closable, .resizable],
    backing: .buffered,
    defer: false)
window.title = "maph mask atlas — \(renderer.count) tiles"
let view = MTKView(frame: window.contentView!.bounds, device: renderer.device)
view.colorPixelFormat = .bgra8Unorm
view.delegate = renderer
view.autoresizingMask = [.width, .height]
window.contentView!.addSubview(view)
window.makeKeyAndOrderFront(nil)
app.activate(ignoringOtherApps: true)
app.run()
