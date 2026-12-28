//! GPU-vs-CPU verification for the maph NCA kernels.
//!
//! Runs the exact WGSL module emitted by `MultiNca::wgsl_module` on a real wgpu device,
//! reads the final f32 state buffer back, and compares it cell-by-cell and channel-by-channel
//! with `MultiField::run` on the CPU.
//!
//! `cargo run --bin nca-verify`

use std::borrow::Cow;

use maph::pipeline::nca::{CHANNELS, Initial, MultiField, MultiNca};
use pollster::FutureExt;
use wgpu::util::DeviceExt;

const SIZE: usize = 64;
const SEED: u64 = 0x5eed;

#[derive(Debug)]
struct Error {
    max_abs: f32,
    rms: f32,
    rel_l2: f32,
    over_1e5: usize,
    total: usize,
    gpu_range: (f32, f32),
    cpu_range: (f32, f32),
}

fn gpu_run(nca: &MultiNca, initial: &[f32], frames: usize) -> Vec<f32> {
    pollster::block_on(async {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::HighPerformance,
                compatible_surface: None,
                force_fallback_adapter: false,
                apply_limit_buckets: false,
            })
            .await
            .expect("an adapter");
        let (device, queue) = adapter
            .request_device(&wgpu::DeviceDescriptor::default())
            .await
            .expect("a device");

        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("nca_verify_shader"),
            source: wgpu::ShaderSource::Wgsl(Cow::from(nca.wgsl_module(SIZE))),
        });
        let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
            label: Some("nca_verify_step"),
            layout: None,
            module: &shader,
            entry_point: Some("step"),
            compilation_options: Default::default(),
            cache: None,
        });
        let layout = pipeline.get_bind_group_layout(0);

        let bytes = (SIZE * SIZE * CHANNELS * 4) as u64;
        let initial_bytes: Vec<u8> = initial.iter().flat_map(|v| v.to_le_bytes()).collect();
        let make_state = |label: &'static str| {
            device.create_buffer(&wgpu::BufferDescriptor {
                label: Some(label),
                size: bytes,
                usage: wgpu::BufferUsages::STORAGE
                    | wgpu::BufferUsages::COPY_SRC
                    | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            })
        };
        let a = make_state("nca.a");
        let b = make_state("nca.b");
        queue.write_buffer(&a, 0, &initial_bytes);
        queue.write_buffer(&b, 0, &initial_bytes);

        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("nca.plot"),
            size: wgpu::Extent3d {
                width: SIZE as u32,
                height: SIZE as u32,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba16Float,
            usage: wgpu::TextureUsages::STORAGE_BINDING,
            view_formats: &[],
        });
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());

        let bind_group = |src: &wgpu::Buffer, dst: &wgpu::Buffer| {
            device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("nca.bind"),
                layout: &layout,
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: src.as_entire_binding(),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: dst.as_entire_binding(),
                    },
                    wgpu::BindGroupEntry {
                        binding: 2,
                        resource: wgpu::BindingResource::TextureView(&view),
                    },
                ],
            })
        };
        let a_to_b = bind_group(&a, &b);
        let b_to_a = bind_group(&b, &a);

        let passes_per_frame = if nca.skip_frames { 4 } else { 1 };
        let substeps = frames * passes_per_frame;
        let side = (SIZE as u32).div_ceil(8);
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
        let mut flip = false;
        for _ in 0..substeps {
            let group = if flip { &b_to_a } else { &a_to_b };
            let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor::default());
            pass.set_bind_group(0, group, &[]);
            pass.set_pipeline(&pipeline);
            pass.dispatch_workgroups(side, side, 1);
            flip = !flip;
        }
        let final_buffer = if flip { &b } else { &a };
        let staging = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("nca.readback"),
            size: bytes,
            usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        encoder.copy_buffer_to_buffer(final_buffer, 0, &staging, 0, bytes);
        queue.submit(Some(encoder.finish()));

        let slice = staging.slice(..);
        let (tx, rx) = std::sync::mpsc::channel();
        slice.map_async(wgpu::MapMode::Read, move |result| {
            tx.send(result).expect("the callback is still alive");
        });
        device
            .poll(wgpu::PollType::wait_indefinitely())
            .expect("the device polls");
        rx.recv().expect("the map callback fires").expect("mapping works");
        let mapped = slice.get_mapped_range().expect("mapped range");
        let floats: Vec<f32> = mapped
            .chunks_exact(4)
            .map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]]))
            .collect();
        drop(mapped);
        staging.unmap();
        floats
    })
}

fn compare(gpu: &[f32], cpu: &[f32]) -> Error {
    assert_eq!(gpu.len(), cpu.len());
    let mut max_abs = 0.0f32;
    let mut sum_sq = 0.0f64;
    let mut cpu_sq = 0.0f64;
    let mut over = 0usize;
    let mut gpu_range = (f32::INFINITY, f32::NEG_INFINITY);
    let mut cpu_range = (f32::INFINITY, f32::NEG_INFINITY);
    for (&g, &c) in gpu.iter().zip(cpu) {
        let d = (g - c).abs();
        max_abs = max_abs.max(d);
        sum_sq += (d as f64) * (d as f64);
        cpu_sq += (c as f64) * (c as f64);
        if d > 1e-5 {
            over += 1;
        }
        gpu_range.0 = gpu_range.0.min(g);
        gpu_range.1 = gpu_range.1.max(g);
        cpu_range.0 = cpu_range.0.min(c);
        cpu_range.1 = cpu_range.1.max(c);
    }
    let n = gpu.len() as f64;
    Error {
        max_abs,
        rms: (sum_sq / n).sqrt() as f32,
        rel_l2: (sum_sq.sqrt() / cpu_sq.sqrt().max(1e-30)) as f32,
        over_1e5: over,
        total: gpu.len(),
        gpu_range,
        cpu_range,
    }
}

fn run_case(name: &str, mut nca: MultiNca, initial: Initial, frames: usize) {
    nca.quantize = false; // the GPU path is the full-float one
    let start = nca.init(initial, SIZE, SIZE, SEED);
    let cpu = start.run(&nca, frames);
    let gpu = gpu_run(&nca, &start.cells, frames);
    let err = compare(&gpu, &cpu.cells);
    let finite = gpu.iter().all(|v| v.is_finite());
    println!(
        "{name:<16} frames {frames:>3}  max|d| {:>9.2e}  rms {:>9.2e}  relL2 {:>9.2e}  >1e-5 {:>5}/{:<6}  gpu[{:+.3},{:+.3}] cpu[{:+.3},{:+.3}] finite={finite}",
        err.max_abs,
        err.rms,
        err.rel_l2,
        err.over_1e5,
        err.total,
        err.gpu_range.0,
        err.gpu_range.1,
        err.cpu_range.0,
        err.cpu_range.1,
    );
}

fn main() {
    println!("wgpu GPU vs CPU, {SIZE}x{SIZE} Torus, seed {SEED:#x}, f32 state");
    let cases = [
        ("worms", "worms", 30),
        ("fabric", "fabric", 30),
        ("stars", "stars", 30),
        ("pathways", "pathways", 30),
        ("virtual_photons", "virtual_photons", 30),
        ("slime_mold", "slime_mold", 30),
    ];
    for (label, preset, frames) in cases {
        let (nca, initial) = MultiNca::from_preset(preset).expect(preset);
        run_case(label, nca, initial, frames);
    }
    let random = MultiNca::random(2, SEED, true);
    run_case("random r2", random, Initial::Random, 10);

    // Show whether the discrepancy grows with the horizon: worms at 1, 10, 30, 120 frames.
    let (nca, initial) = MultiNca::from_preset("worms").expect("worms");
    for frames in [1, 10, 30, 120] {
        run_case("worms*horizon", nca.clone(), initial, frames);
    }
}
