// The live mask stream: the whole family painted left to right, wrapped at the window width.
//
//   atlas_view <masks.bin>                    (live window: scroll to pan the stream, pinch to zoom)
//   atlas_view --png <masks.bin> <out.png>    (4096x4096, 256 tiles across, offscreen check)
//
// The stream is linear: tile i sits at column (i mod cols), row (i / cols). `cols` is not a property of the
// data — the window size decides it (window pixels across / (TILE * scale)); resizing the window rewraps the
// same stream. Shapes stay const generic: TILE = 16 bits per side, (start, cols, scale) is a small uniform
// struct, and the mask buffer is the batch protocol file. Build:
// `swiftc -O atlas_view.swift -o atlas_view`.
import AppKit
import Metal
import MetalKit

let TILE = 16

let msl = """
#include <metal_stdlib>
using namespace metal;
constant uint TILE = 16;

struct Params {
    uint start;   // linear index of the tile at the top-left of the view (or tile-row offset in zAtlas mode)
    uint cols;    // tiles across the view (window width decides)
    uint scale;   // window pixels per mask bit (1 = 16 px per tile side)
    uint zTile;   // 1 = bit order inside the tile is Morton-interleaved (x low, y high)
    uint zAtlas;  // 1 = tile index is Morton-interleaved over a 256x256 dyadic grid
};

inline uint interleave4(uint a, uint b) {
    uint m = 0;
    for (uint i = 0; i < 4; i++) {
        m |= ((a >> i) & 1) << (2 * i);
        m |= ((b >> i) & 1) << (2 * i + 1);
    }
    return m;
}

inline uint interleave8(uint a, uint b) {
    uint m = 0;
    for (uint i = 0; i < 8; i++) {
        m |= ((a >> i) & 1) << (2 * i);
        m |= ((b >> i) & 1) << (2 * i + 1);
    }
    return m;
}

kernel void expand(device const ulong* masks [[buffer(0)]],
                   constant uint& count [[buffer(1)]],
                   constant Params& p [[buffer(2)]],
                   texture2d<uint, access::write> out [[texture(0)]],
                   uint2 gid [[thread_position_in_grid]]) {
    uint px = gid.x / p.scale, py = gid.y / p.scale;
    uint tcol = px / TILE, trow = py / TILE;
    uint idx = p.start + trow * p.cols + tcol;
    if (p.zAtlas == 1) idx = interleave8(tcol, trow + p.start);
    else if (p.zAtlas == 2) idx = interleave8(trow + p.start, tcol);
    uint lx = px % TILE, ly = py % TILE;
    uint on = 0;
    if (idx < count) {
        uint bit = p.zTile != 0 ? interleave4(lx, ly) : ly * TILE + lx;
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

fragment float4 fs(VOut in [[stage_in]], texture2d<uint> view [[texture(0)]]) {
    float2 size = float2(float(view.get_width()), float(view.get_height()));
    uint2 c = uint2(clamp(in.uv * size, float2(0.0), size - 1.0));
    uint4 v = view.read(c);
    return float4(float(v.x) / 255.0, float(v.y) / 255.0, float(v.z) / 255.0, 1.0);
}
"""

final class Renderer: NSObject, MTKViewDelegate {
    let device: MTLDevice
    let queue: MTLCommandQueue
    let computePipeline: MTLComputePipelineState
    let renderPipeline: MTLRenderPipelineState
    let masksBuffer: MTLBuffer
    let count: UInt32
    var viewTexture: MTLTexture?
    var start: UInt32 = 0
    var scale: UInt32 = 1
    var cols: UInt32 = 1
    /// Explicit wrap width (tiles across) while sweeping frequencies; 0 = the window width decides.
    var manualCols: UInt32 = 0
    var zTile: UInt32 = 0
    var zAtlas: UInt32 = 0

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
        self.device = device
        self.queue = queue
        self.computePipeline = computePipeline
        self.renderPipeline = renderPipeline
        self.masksBuffer = masksBuffer
        self.count = UInt32(count)
    }

    /// Resize the target texture to the drawable and rewrap the stream: cols = width / (TILE * scale).
    func fit(width: Int, height: Int) {
        if viewTexture == nil || viewTexture!.width != width || viewTexture!.height != height {
            let desc = MTLTextureDescriptor.texture2DDescriptor(
                pixelFormat: .rgba8Uint, width: max(width, 1), height: max(height, 1), mipmapped: false)
            desc.usage = [.shaderRead, .shaderWrite]
            desc.storageMode = .shared
            viewTexture = device.makeTexture(descriptor: desc)
        }
        let windowCols = UInt32(max(Int(width) / (TILE * Int(scale)), 1))
        cols = manualCols != 0 ? manualCols : windowCols
    }

    func expand(in commandBuffer: MTLCommandBuffer, width: Int, height: Int) {
        guard let texture = viewTexture, let encoder = commandBuffer.makeComputeCommandEncoder() else { return }
        var n = count
        var params = (start, cols, scale, zTile, zAtlas)
        let countBuffer = device.makeBuffer(bytes: &n, length: 4, options: .storageModeShared)!
        let paramsBuffer = device.makeBuffer(bytes: &params, length: MemoryLayout.size(ofValue: params),
                                             options: .storageModeShared)!
        encoder.setComputePipelineState(computePipeline)
        encoder.setBuffer(masksBuffer, offset: 0, index: 0)
        encoder.setBuffer(countBuffer, offset: 0, index: 1)
        encoder.setBuffer(paramsBuffer, offset: 0, index: 2)
        encoder.setTexture(texture, index: 0)
        let tg = TILE
        let groups = MTLSize(width: (width + tg - 1) / tg, height: (height + tg - 1) / tg, depth: 1)
        encoder.dispatchThreadgroups(groups, threadsPerThreadgroup: MTLSize(width: tg, height: tg, depth: 1))
        encoder.endEncoding()
    }

    func mtkView(_ view: MTKView, drawableSizeWillChange size: CGSize) {
        fit(width: Int(size.width), height: Int(size.height))
    }

    func draw(in view: MTKView) {
        let width = Int(view.drawableSize.width), height = Int(view.drawableSize.height)
        guard width > 0, height > 0, let drawable = view.currentDrawable,
              let pass = view.currentRenderPassDescriptor,
              let commandBuffer = queue.makeCommandBuffer()
        else { return }
        fit(width: width, height: height)
        view.window?.title = "maph mask stream — \(count) tiles · cols \(cols) · scale \(scale) · start \(start) · zTile \(zTile) · zAtlas \(zAtlas)"
        expand(in: commandBuffer, width: width, height: height)
        guard let encoder = commandBuffer.makeRenderCommandEncoder(descriptor: pass),
              let texture = viewTexture
        else { return }
        encoder.setRenderPipelineState(renderPipeline)
        encoder.setFragmentTexture(texture, index: 0)
        encoder.drawPrimitives(type: .triangle, vertexStart: 0, vertexCount: 3)
        encoder.endEncoding()
        commandBuffer.present(drawable)
        commandBuffer.commit()
    }
}

/// The view that turns trackpad gestures into stream motion: two-finger scroll pans rows of the stream,
/// pinch changes the pixel scale (and so the wrap width), space/j/k also pan.
final class StreamView: MTKView {
    weak var renderer: Renderer?
    var scrollCarry: CGFloat = 0

    override var acceptsFirstResponder: Bool { true }

    override func scrollWheel(with event: NSEvent) {
        guard let renderer else { return }
        let tilePx = CGFloat(TILE * Int(renderer.scale))
        scrollCarry += event.scrollingDeltaY
        let rows = Int(scrollCarry / tilePx)
        if rows != 0 {
            scrollCarry -= CGFloat(rows) * tilePx
            let delta = renderer.zAtlas != 0 ? rows : rows * Int(renderer.cols)
            let next = Int(renderer.start) - delta
            renderer.start = UInt32(min(max(next, 0), 255))
        }
    }

    override func magnify(with event: NSEvent) {
        guard let renderer else { return }
        let old = CGFloat(renderer.scale)
        let next = min(max(old * (1 + event.magnification), 1), 16)
        let rounded = UInt32(next.rounded())
        if rounded != renderer.scale {
            renderer.scale = rounded
            let size = drawableSize
            renderer.fit(width: Int(size.width), height: Int(size.height))
        }
    }

    static let FREQS: [UInt32] = [16, 18, 24, 32, 36, 48, 56, 64, 72, 96, 128, 144, 192, 256, 288, 384, 512]

    override func keyDown(with event: NSEvent) {
        guard let renderer else { return }
        switch event.charactersIgnoringModifiers {
        case ",":
            let cur = renderer.manualCols == 0 ? renderer.cols : renderer.manualCols
            let step = StreamView.FREQS.last(where: { $0 < cur }) ?? StreamView.FREQS[0]
            renderer.manualCols = step
        case ".":
            let cur = renderer.manualCols == 0 ? renderer.cols : renderer.manualCols
            let step = StreamView.FREQS.first(where: { $0 > cur }) ?? StreamView.FREQS.last!
            renderer.manualCols = step
        case "w":
            renderer.manualCols = 0
        case "z":
            renderer.zTile = renderer.zTile == 0 ? 1 : 0
        case "Z":
            renderer.zAtlas = renderer.zAtlas == 0 ? 1 : 0
            renderer.start = 0
        case "b":
            renderer.zAtlas = (renderer.zAtlas + 1) % 3
            renderer.start = 0
        case " ":
            let page = max(Int(drawableSize.height) / (TILE * Int(renderer.scale)), 1) * Int(renderer.cols)
            renderer.start = UInt32(min(Int(renderer.start) + page, Int(renderer.count) - 1))
        case "0":
            renderer.start = 0
        case "j":
            renderer.start = UInt32(min(Int(renderer.start) + Int(renderer.cols), Int(renderer.count) - 1))
        case "k":
            renderer.start = UInt32(max(Int(renderer.start) - Int(renderer.cols), 0))
        default:
            super.keyDown(with: event)
        }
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
    // Offscreen check: the same stream at 4096x4096, 256 tiles across.
    let side = 4096
    renderer.scale = 1
    renderer.fit(width: side, height: side)
    let commandBuffer = renderer.queue.makeCommandBuffer()!
    renderer.expand(in: commandBuffer, width: side, height: side)
    let byteCount = side * side * 4
    let readback = renderer.device.makeBuffer(length: byteCount, options: .storageModeShared)!
    let blit = commandBuffer.makeBlitCommandEncoder()!
    blit.copy(from: renderer.viewTexture!, sourceSlice: 0, sourceLevel: 0,
              sourceOrigin: MTLOrigin(x: 0, y: 0, z: 0),
              sourceSize: MTLSize(width: side, height: side, depth: 1),
              to: readback, destinationOffset: 0, destinationBytesPerRow: side * 4,
              destinationBytesPerImage: byteCount)
    blit.endEncoding()
    commandBuffer.commit()
    commandBuffer.waitUntilCompleted()
    let rep = NSBitmapImageRep(
        bitmapDataPlanes: nil, pixelsWide: side, pixelsHigh: side, bitsPerSample: 8, samplesPerPixel: 4,
        hasAlpha: true, isPlanar: false, colorSpaceName: .deviceRGB, bytesPerRow: side * 4, bitsPerPixel: 32)!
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
window.title = "maph mask stream — \(renderer.count) tiles"
let view = StreamView(frame: window.contentView!.bounds, device: renderer.device)
view.colorPixelFormat = .bgra8Unorm
view.delegate = renderer
view.renderer = renderer
view.autoresizingMask = [.width, .height]
window.contentView!.addSubview(view)
window.makeKeyAndOrderFront(nil)
window.makeFirstResponder(view)
app.activate(ignoringOtherApps: true)
app.run()
