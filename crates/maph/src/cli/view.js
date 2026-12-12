// The harness every page shares.
//
// A page supplies one fragment shader and one function that sets its uniforms from the view state. Everything else --
// the context, the quad, the compile, the resize, the drag, the wheel, the keys, the frame loop, and the error panel
// that shows a shader that failed to compile -- is here, once, so a new page is a shader and not a five-hundred-line
// file.
//
// Loaded as a classic script, not a module: a page opened from `file://` cannot load modules, and the pages are meant
// to open by double-clicking.
//
// The generated GLSL block still belongs in the page, between its markers, because that is what `maph glsl --write`
// splices. This file contains no mathematics and makes no claim.

/**
 * @param {object} options
 * @param {string} options.fragment  the fragment shader source, with the generated block already spliced in
 * @param {string[]} [options.uniforms]  uniform names to look up; `u_res` and `u_time` are always provided
 * @param {(uniforms: object, view: object, gl: WebGLRenderingContext) => void} [options.frame]  called per frame
 * @param {(view: object, dx: number) => void} [options.dragX]  horizontal drag; the default moves the pan
 * @param {(view: object, deltaY: number) => void} [options.zoom]  the wheel, after `view.zoom` is updated
 * @param {(view: object, key: string) => void} [options.key]  a key going down
 * @param {string} [options.canvas]  id of the canvas; defaults to `view`
 */
function maphView(options) {
  const canvas = document.getElementById(options.canvas || 'view');
  const gl = canvas.getContext('webgl', { antialias: true, alpha: false, preserveDrawingBuffer: true });
  if (!gl) {
    document.body.innerHTML = '<p style="color:#fff;font:14px monospace;padding:24px">WebGL unavailable.</p>';
    throw new Error('no webgl');
  }

  const vert = 'attribute vec2 a_pos;\nvoid main() { gl_Position = vec4(a_pos, 0.0, 1.0); }\n';

  function compile(type, source) {
    const s = gl.createShader(type);
    gl.shaderSource(s, source);
    gl.compileShader(s);
    if (!gl.getShaderParameter(s, gl.COMPILE_STATUS)) {
      const log = gl.getShaderInfoLog(s);
      document.body.innerHTML =
        '<pre style="color:#f88;font:12px monospace;padding:24px;white-space:pre-wrap">' +
        log.replace(/</g, '&lt;') + '</pre>';
      throw new Error(log);
    }
    return s;
  }

  const program = gl.createProgram();
  gl.attachShader(program, compile(gl.VERTEX_SHADER, vert));
  gl.attachShader(program, compile(gl.FRAGMENT_SHADER, options.fragment));
  gl.linkProgram(program);
  if (!gl.getProgramParameter(program, gl.LINK_STATUS)) {
    throw new Error(gl.getProgramInfoLog(program));
  }
  gl.useProgram(program);

  const buffer = gl.createBuffer();
  gl.bindBuffer(gl.ARRAY_BUFFER, buffer);
  gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1, -1, 3, -1, -1, 3]), gl.STATIC_DRAW);
  const aPos = gl.getAttribLocation(program, 'a_pos');
  gl.enableVertexAttribArray(aPos);
  gl.vertexAttribPointer(aPos, 2, gl.FLOAT, false, 0, 0);

  const uniforms = {};
  for (const name of ['u_res', 'u_time', ...(options.uniforms || [])]) {
    uniforms[name] = gl.getUniformLocation(program, name);
  }

  // The view state, and the only state a page gets: a clock, a zoom, a pan, and which keys are down.
  const view = {
    time: 0, zoom: 1, panX: 0, panY: 0, dragging: false, keys: Object.create(null),
    width: 0, height: 0,
  };

  function resize() {
    const dpr = Math.min(window.devicePixelRatio || 1, 2);
    canvas.width = Math.floor(innerWidth * dpr);
    canvas.height = Math.floor(innerHeight * dpr);
    gl.viewport(0, 0, canvas.width, canvas.height);
    view.width = canvas.width;
    view.height = canvas.height;
  }
  addEventListener('resize', resize);
  resize();

  let held = 0;
  addEventListener('mousedown', (e) => { view.dragging = true; held = e.clientX; canvas.classList.add('dragging'); });
  addEventListener('mouseup', () => { view.dragging = false; canvas.classList.remove('dragging'); });
  addEventListener('mousemove', (e) => {
    if (!view.dragging) return;
    const dx = e.clientX - held;
    held = e.clientX;
    if (options.dragX) options.dragX(view, dx / innerWidth);
    else view.panX -= dx / innerWidth / Math.max(view.zoom, 1e-6);
  });
  addEventListener('wheel', (e) => {
    view.zoom *= Math.exp(-e.deltaY * 0.001);
    if (options.zoom) options.zoom(view, e.deltaY);
  }, { passive: true });
  addEventListener('keydown', (e) => { view.keys[e.key.toLowerCase()] = true; if (options.key) options.key(view, e.key); });
  addEventListener('keyup', (e) => { view.keys[e.key.toLowerCase()] = false; });

  let last = performance.now();
  function frame(now) {
    const dt = Math.min((now - last) / 1000, 0.05);
    last = now;
    view.time += dt;
    gl.uniform2f(uniforms.u_res, view.width, view.height);
    gl.uniform1f(uniforms.u_time, view.time);
    if (options.frame) options.frame(uniforms, view, gl);
    gl.drawArrays(gl.TRIANGLES, 0, 3);
    requestAnimationFrame(frame);
  }
  requestAnimationFrame(frame);

  return { gl, uniforms, view };
}
