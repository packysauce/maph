// The harness every portfolio scene shares.
//
// A scene supplies one fragment shader, a declarative table of SliderSocket controls (matching Blender's
// `NodeSocketFloat` / `NodeSocketInt` `(name, default, min, max, step)` shape), optional presets, and optional
// hooks (`frame`, `drag`, `dragX`, `zoom`, `hover`, `key`). Everything else — the WebGL context, resize,
// animation lifecycle (cleanly torn down on scene switch!), slider/preset/play/reset/hide-UI wiring, URL
// hash state, hover coordinates, and shader compile error overlay — lives here once.
//
// Loaded as a classic script, not a module: pages open cleanly from `file://` as well as GitHub Pages.
// This file contains no mathematics and makes no claim.

/**
 * @param {object} options
 * @param {string} options.fragment       fragment shader source (prelude + scene main)
 * @param {string[]} [options.uniforms]   uniform names beyond `u_res`, `u_time`, `u_mouse`, and slider uniforms
 * @param {Array<object>} [options.sockets]  declarative SliderSocket definitions: { id, uniform, label, min, max, step, value, fmt? }
 * @param {Array<object>} [options.presets]  declarative preset buttons: { label, values, accent? }
 * @param {HTMLElement} [options.deck]    container where slider & preset widgets are rendered
 * @param {HTMLElement} [options.readout] optional hover/status readout element
 * @param {boolean} [options.autoplay]    whether time advances automatically (default true)
 * @param {(uniforms, view, gl, state) => void} [options.frame]
 * @param {(view, dx, dy, state) => void} [options.drag]
 * @param {(view, dx, state) => void} [options.dragX]
 * @param {(view, deltaY, state) => void} [options.zoom]
 * @param {(view, mx, my, state) => string|void} [options.hover]
 * @param {(view, key, state) => void} [options.key]
 * @param {string} [options.canvas]
 */
function maphView(options) {
  const canvas = document.getElementById(options.canvas || 'view');
  const gl = canvas.getContext('webgl', { antialias: true, alpha: false, preserveDrawingBuffer: true });
  if (!gl) {
    document.body.innerHTML = '<p style="color:#fff;font:14px monospace;padding:24px">WebGL unavailable.</p>';
    throw new Error('no webgl');
  }

  const errBox = document.getElementById('error');
  if (errBox) errBox.style.display = 'none';

  const vert = 'attribute vec2 a_pos;\nvoid main() { gl_Position = vec4(a_pos, 0.0, 1.0); }\n';

  function compile(type, source) {
    const s = gl.createShader(type);
    gl.shaderSource(s, source);
    gl.compileShader(s);
    if (!gl.getShaderParameter(s, gl.COMPILE_STATUS)) {
      const log = gl.getShaderInfoLog(s);
      if (errBox) {
        errBox.textContent = log;
        errBox.style.display = 'block';
      } else {
        document.body.innerHTML =
          '<pre style="color:#f88;font:12px monospace;padding:24px;white-space:pre-wrap">' +
          log.replace(/</g, '&lt;') + '</pre>';
      }
      throw new Error(log);
    }
    return s;
  }

  const vs = compile(gl.VERTEX_SHADER, vert);
  const fs = compile(gl.FRAGMENT_SHADER, options.fragment);
  const program = gl.createProgram();
  gl.attachShader(program, vs);
  gl.attachShader(program, fs);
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

  const sockets = options.sockets || [];
  const presets = options.presets || [];
  const uniformNames = new Set(['u_res', 'u_time', 'u_mouse', ...(options.uniforms || [])]);
  for (const s of sockets) uniformNames.add(s.uniform);

  const uniforms = {};
  for (const name of uniformNames) {
    uniforms[name] = gl.getUniformLocation(program, name);
  }

  // Live socket state: every SliderSocket writes straight into `state[socket.id]` AND its GLSL uniform!
  const defaults = {};
  const state = {};
  const controls = {};
  for (const s of sockets) {
    defaults[s.id] = s.value;
    state[s.id] = s.value;
  }

  const view = {
    time: 0,
    zoom: 1,
    panX: 0,
    panY: 0,
    mouseX: 0.5,
    mouseY: 0.5,
    hovering: false,
    dragging: false,
    playing: options.autoplay !== false,
    keys: Object.create(null),
    width: 0,
    height: 0,
    state,
    setSocket(id, value) {
      const c = controls[id];
      if (!c) return;
      const clamped = Math.min(c.spec.max, Math.max(c.spec.min, Number(value)));
      state[id] = clamped;
      c.input.value = String(clamped);
      c.output.textContent = formatVal(clamped, c.spec);
    },
    reset() {
      for (const s of sockets) view.setSocket(s.id, defaults[s.id]);
      view.zoom = 1;
      view.panX = 0;
      view.panY = 0;
    },
  };

  function formatVal(val, spec) {
    if (spec.step >= 1) return String(Math.round(val));
    if (spec.step >= 0.1) return val.toFixed(1);
    return val.toFixed(2);
  }

  // Build reactive Blender-inspired slider deck + preset pills inside `options.deck`
  const deck = options.deck;
  if (deck) {
    deck.innerHTML = '';

    if (presets.length > 0) {
      const pRow = document.createElement('div');
      pRow.className = 'preset-row';
      for (const p of presets) {
        const btn = document.createElement('button');
        btn.type = 'button';
        btn.className = 'pill-btn' + (p.accent ? ' accent' : '');
        btn.textContent = p.label;
        btn.addEventListener('click', () => {
          for (const [k, v] of Object.entries(p.values || {})) {
            view.setSocket(k, v);
          }
        });
        pRow.appendChild(btn);
      }
      deck.appendChild(pRow);
    }

    if (sockets.length > 0) {
      const grid = document.createElement('div');
      grid.className = 'socket-list';
      for (const spec of sockets) {
        const row = document.createElement('div');
        row.className = 'socket-row';

        const label = document.createElement('label');
        label.htmlFor = 'sock-' + spec.id;
        label.textContent = spec.label;
        label.title = spec.uniform + ' [' + spec.min + ' .. ' + spec.max + ']';

        const input = document.createElement('input');
        input.type = 'range';
        input.id = 'sock-' + spec.id;
        input.min = String(spec.min);
        input.max = String(spec.max);
        input.step = String(spec.step);
        input.value = String(spec.value);

        const output = document.createElement('output');
        output.htmlFor = input.id;
        output.textContent = formatVal(spec.value, spec);

        input.addEventListener('input', () => {
          const v = Number(input.value);
          state[spec.id] = v;
          output.textContent = formatVal(v, spec);
        });

        row.appendChild(label);
        row.appendChild(input);
        row.appendChild(output);
        grid.appendChild(row);
        controls[spec.id] = { spec, input, output };
      }
      deck.appendChild(grid);
    }

    const actions = document.createElement('div');
    actions.className = 'deck-actions';

    const playBtn = document.createElement('button');
    playBtn.type = 'button';
    playBtn.className = 'pill-btn' + (view.playing ? ' active' : '');
    const syncPlay = () => {
      playBtn.textContent = view.playing ? 'pause' : 'play';
      playBtn.classList.toggle('active', view.playing);
    };
    syncPlay();
    playBtn.addEventListener('click', () => {
      view.playing = !view.playing;
      syncPlay();
    });

    const resetBtn = document.createElement('button');
    resetBtn.type = 'button';
    resetBtn.className = 'pill-btn';
    resetBtn.textContent = 'reset';
    resetBtn.addEventListener('click', () => view.reset());

    actions.appendChild(playBtn);
    actions.appendChild(resetBtn);
    deck.appendChild(actions);

    const kbd = document.createElement('div');
    kbd.className = 'kbd-hint';
    kbd.innerHTML = '<kbd>space</kbd> play · <kbd>r</kbd> reset · <kbd>h</kbd> hide ui';
    deck.appendChild(kbd);
    view._syncPlay = syncPlay;
  }

  function resize() {
    const dpr = Math.min(window.devicePixelRatio || 1, 2);
    const rect = canvas.getBoundingClientRect();
    const w = Math.max(1, Math.floor((rect.width || innerWidth) * dpr));
    const h = Math.max(1, Math.floor((rect.height || innerHeight) * dpr));
    if (canvas.width !== w || canvas.height !== h) {
      canvas.width = w;
      canvas.height = h;
    }
    gl.viewport(0, 0, canvas.width, canvas.height);
    view.width = canvas.width;
    view.height = canvas.height;
  }
  resize();

  let heldX = 0;
  let heldY = 0;
  const onMouseDown = (e) => {
    if (e.target !== canvas) return;
    view.dragging = true;
    heldX = e.clientX;
    heldY = e.clientY;
    canvas.classList.add('dragging');
  };
  const onMouseUp = () => {
    view.dragging = false;
    canvas.classList.remove('dragging');
  };
  const onMouseMove = (e) => {
    const rect = canvas.getBoundingClientRect();
    view.mouseX = (e.clientX - rect.left) / Math.max(rect.width, 1);
    view.mouseY = 1.0 - (e.clientY - rect.top) / Math.max(rect.height, 1);
    view.hovering = e.target === canvas;
    if (options.hover && options.readout && view.hovering) {
      const msg = options.hover(view, view.mouseX, view.mouseY, state);
      if (typeof msg === 'string') options.readout.textContent = msg;
    }
    if (!view.dragging) return;
    const dx = e.clientX - heldX;
    const dy = e.clientY - heldY;
    heldX = e.clientX;
    heldY = e.clientY;
    if (options.drag) {
      options.drag(view, dx / Math.max(rect.width, 1), dy / Math.max(rect.height, 1), state);
    } else if (options.dragX) {
      options.dragX(view, dx / Math.max(rect.width, 1), state);
    } else {
      view.panX -= dx / Math.max(rect.width, 1) / Math.max(view.zoom, 1e-6);
      view.panY += dy / Math.max(rect.height, 1) / Math.max(view.zoom, 1);
    }
  };
  const onWheel = (e) => {
    if (e.target !== canvas) return;
    view.zoom *= Math.exp(-e.deltaY * 0.001);
    if (options.zoom) options.zoom(view, e.deltaY, state);
  };
  const onKeyDown = (e) => {
    if (e.target && (e.target.tagName === 'INPUT' || e.target.tagName === 'TEXTAREA')) return;
    const k = e.key.toLowerCase();
    view.keys[k] = true;
    if (k === ' ') {
      e.preventDefault();
      view.playing = !view.playing;
      if (view._syncPlay) view._syncPlay();
    } else if (k === 'r') {
      view.reset();
    }
    if (options.key) options.key(view, e.key, state);
  };
  const onKeyUp = (e) => {
    view.keys[e.key.toLowerCase()] = false;
  };

  addEventListener('resize', resize);
  addEventListener('mousedown', onMouseDown);
  addEventListener('mouseup', onMouseUp);
  addEventListener('mousemove', onMouseMove);
  canvas.addEventListener('wheel', onWheel, { passive: true });
  addEventListener('keydown', onKeyDown);
  addEventListener('keyup', onKeyUp);

  let rafId = 0;
  let last = performance.now();
  let disposed = false;

  function frame(now) {
    if (disposed) return;
    const dt = Math.min((now - last) / 1000, 0.05);
    last = now;
    if (view.playing) view.time += dt;

    gl.uniform2f(uniforms.u_res, view.width, view.height);
    gl.uniform1f(uniforms.u_time, view.time);
    if (uniforms.u_mouse) gl.uniform2f(uniforms.u_mouse, view.mouseX, view.mouseY);

    // Push every SliderSocket straight to its GLSL uniform before scene hooks run
    for (const s of sockets) {
      const loc = uniforms[s.uniform];
      if (loc) gl.uniform1f(loc, state[s.id]);
    }
    if (options.frame) options.frame(uniforms, view, gl, state);
    gl.drawArrays(gl.TRIANGLES, 0, 3);
    rafId = requestAnimationFrame(frame);
  }
  rafId = requestAnimationFrame(frame);

  function dispose() {
    disposed = true;
    cancelAnimationFrame(rafId);
    removeEventListener('resize', resize);
    removeEventListener('mousedown', onMouseDown);
    removeEventListener('mouseup', onMouseUp);
    removeEventListener('mousemove', onMouseMove);
    canvas.removeEventListener('wheel', onWheel);
    removeEventListener('keydown', onKeyDown);
    removeEventListener('keyup', onKeyUp);
    gl.deleteProgram(program);
    gl.deleteShader(vs);
    gl.deleteShader(fs);
    gl.deleteBuffer(buffer);
  }

  return { gl, uniforms, view, state, dispose };
}
