// Small WebGL2 helpers: programs, float render targets, fullscreen passes.

const VERT = `#version 300 es
void main(){ vec2 p = vec2((gl_VertexID << 1) & 2, gl_VertexID & 2); gl_Position = vec4(p * 2. - 1., 0., 1.); }`;

export function createGL(canvas) {
    const gl = canvas.getContext('webgl2', {
        alpha: false, antialias: false, depth: false, stencil: false,
        powerPreference: 'high-performance',
    });
    if (!gl)
        throw new Error('WebGL2 is not available');
    if (!gl.getExtension('EXT_color_buffer_float'))
        throw new Error('Float render targets are not available');
    gl.getExtension('OES_texture_float_linear');
    // "flat" values are the same for a whole shape here, so any corner may supply them. Otherwise Windows sends
    // every triangle through an extra, slow step to pick the right one.
    const any = gl.getExtension('WEBGL_provoking_vertex');
    any?.provokingVertexWEBGL(any.FIRST_VERTEX_CONVENTION_WEBGL);
    gl.bindVertexArray(gl.createVertexArray());
    return gl;
}

// Unless told otherwise, some graphics cards round everything read from a texture to 16 bits.
const EXACT = 'precision highp float; precision highp int; precision highp sampler2D; precision highp sampler2DArray;';

// While finished() runs its "start": every program that was made in there.
let started = null;

// The graphics card starts on a program right away and can work on several at once.
// Whoever asks for "loc" first waits until it's done.
export function program(gl, frag, name, vert = VERT) {
    const p = gl.createProgram(), parts = [[gl.VERTEX_SHADER, vert], [gl.FRAGMENT_SHADER, frag]].map(([type, src]) => {
        const s = gl.createShader(type);
        gl.shaderSource(s, src.replace('\n', `\n${EXACT}\n`));
        gl.compileShader(s);
        gl.attachShader(p, s);
        return s;
    });
    gl.linkProgram(p);
    let loc = null;
    const made = {
        p,
        get loc() {
            if (loc)
                return loc;
            if (!gl.getProgramParameter(p, gl.LINK_STATUS))
                throw new Error(`${name}: ${parts.map(s => gl.getShaderInfoLog(s)).find(Boolean) ?? gl.getProgramInfoLog(p)}`);
            loc = {};
            const n = gl.getProgramParameter(p, gl.ACTIVE_UNIFORMS);
            for (let i = 0; i < n; i++) {
                const { name: u } = gl.getActiveUniform(p, i);
                loc[u.replace('[0]', '')] = gl.getUniformLocation(p, u);
            }
            return loc;
        },
    };
    started?.push(made);
    return made;
}

// Waits for the programs that "start" makes, while the page carries on. Throws if one doesn't work on this graphics card.
export async function finished(gl, start) {
    const soon = gl.getExtension('KHR_parallel_shader_compile'), all = started = [];
    try {
        start();
    } finally {
        started = null;
    }
    for (const one of all) {
        while (soon && !gl.isContextLost() && !gl.getProgramParameter(one.p, soon.COMPLETION_STATUS_KHR))
            await new Promise(done => setTimeout(done, 5));
        void one.loc;
    }
}

export function target(gl, w, h, levels = 1) {
    const tex = gl.createTexture();
    gl.bindTexture(gl.TEXTURE_2D, tex);
    gl.texStorage2D(gl.TEXTURE_2D, levels, gl.RGBA16F, w, h);
    for (const [k, v] of [
        [gl.TEXTURE_MIN_FILTER, levels > 1 ? gl.LINEAR_MIPMAP_LINEAR : gl.LINEAR], [gl.TEXTURE_MAG_FILTER, gl.LINEAR],
        [gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE], [gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE],
    ])
        gl.texParameteri(gl.TEXTURE_2D, k, v);
    const fb = gl.createFramebuffer();
    gl.bindFramebuffer(gl.FRAMEBUFFER, fb);
    gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, tex, 0);
    return { tex, fb, w, h };
}

export function freeTarget(gl, t) {
    gl.deleteTexture(t.tex);
    gl.deleteFramebuffer(t.fb);
    gl.deleteFramebuffer(t.rough ?? null);
    t.parts?.forEach(p => gl.deleteRenderbuffer(p));
}

// Pictures as big as the screen take a lot of memory. These are made when they're needed, made again for another
// size, and given back when another look comes on. "make" is target, solidTarget, or something like them.
const kept = new Set();
export function sized(gl, make) {
    let t = null, now = '';
    const free = () => {
        if (t)
            freeTarget(gl, t);
        t = null;
        now = '';
    };
    kept.add(free);
    return (...size) => {
        if (now !== size.join()) {
            free();
            t = make(gl, ...size);
            now = size.join();
        }
        return t;
    };
}

export const giveBack = () => kept.forEach(free => free());

// A picture of real geometry: it has depth, and smooth edges where the graphics card can do that.
export function solidTarget(gl, w, h, samples = 4) {
    const most = gl.getInternalformatParameter(gl.RENDERBUFFER, gl.RGBA16F, gl.SAMPLES)?.[0] ?? 0;
    const flat = target(gl, w, h, 7), fb = gl.createFramebuffer(), parts = [];
    gl.bindFramebuffer(gl.FRAMEBUFFER, fb);
    for (const [spot, format] of [[gl.COLOR_ATTACHMENT0, gl.RGBA16F], [gl.DEPTH_ATTACHMENT, gl.DEPTH_COMPONENT24]]) {
        const part = gl.createRenderbuffer();
        gl.bindRenderbuffer(gl.RENDERBUFFER, part);
        gl.renderbufferStorageMultisample(gl.RENDERBUFFER, Math.min(samples, most), format, w, h);
        gl.framebufferRenderbuffer(gl.FRAMEBUFFER, spot, gl.RENDERBUFFER, part);
        parts.push(part);
    }
    return { ...flat, rough: fb, parts };
}

export function openSolid(gl, t) {
    gl.bindFramebuffer(gl.FRAMEBUFFER, t.rough);
    gl.viewport(0, 0, t.w, t.h);
    gl.clearColor(0, 0, 0, 0);
    gl.clearDepth(1);
    gl.enable(gl.DEPTH_TEST);
    gl.depthFunc(gl.LESS);
    gl.clear(gl.COLOR_BUFFER_BIT | gl.DEPTH_BUFFER_BIT);
}

// Smooth the edges and make the smaller copies that blurry lookups use.
export function closeSolid(gl, t) {
    gl.disable(gl.DEPTH_TEST);
    gl.bindFramebuffer(gl.READ_FRAMEBUFFER, t.rough);
    gl.bindFramebuffer(gl.DRAW_FRAMEBUFFER, t.fb);
    gl.blitFramebuffer(0, 0, t.w, t.h, 0, 0, t.w, t.h, gl.COLOR_BUFFER_BIT, gl.NEAREST);
    gl.invalidateFramebuffer(gl.READ_FRAMEBUFFER, [gl.COLOR_ATTACHMENT0, gl.DEPTH_ATTACHMENT]);
    gl.bindTexture(gl.TEXTURE_2D, t.tex);
    gl.generateMipmap(gl.TEXTURE_2D);
}

// The corners of a sheet of "across" by "down" squares. The vertex shader bends it into a shape:
// corner number = row * (across + 1) + column.
export function weave(gl, across, down) {
    const list = new Uint32Array(across * down * 6), before = gl.getParameter(gl.VERTEX_ARRAY_BINDING), corners = gl.createBuffer();
    let n = 0;
    for (let y = 0; y < down; y++) {
        for (let x = 0; x < across; x++) {
            const a = y * (across + 1) + x, b = a + across + 1;
            list.set([a, b, a + 1, a + 1, b, b + 1], n);
            n += 6;
        }
    }
    gl.bindVertexArray(null);
    gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, corners);
    gl.bufferData(gl.ELEMENT_ARRAY_BUFFER, list, gl.STATIC_DRAW);
    gl.bindVertexArray(before);
    return { corners, count: n, across, down };
}

// One small shape, drawn once for every row of numbers. A row is a few vec4s. The shape is a few loose
// corners, or a sheet from weave().
export function stamps(gl, rows, vecs, sheet = null) {
    const before = gl.getParameter(gl.VERTEX_ARRAY_BINDING), vao = gl.createVertexArray(), buffer = gl.createBuffer(), stride = vecs * 16;
    gl.bindVertexArray(vao);
    if (sheet)
        gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, sheet.corners);
    gl.bindBuffer(gl.ARRAY_BUFFER, buffer);
    gl.bufferData(gl.ARRAY_BUFFER, rows, gl.STATIC_DRAW);
    for (let i = 0; i < vecs; i++) {
        gl.enableVertexAttribArray(i);
        gl.vertexAttribDivisor(i, 1);
    }
    gl.bindVertexArray(before);
    return {
        count: rows.length / vecs / 4,
        // "other": the same rows, but with another sheet.
        draw(corners, first, count, other = sheet) {
            if (count <= 0)
                return;
            gl.bindVertexArray(vao);
            if (other)
                gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, other.corners);
            gl.bindBuffer(gl.ARRAY_BUFFER, buffer);
            for (let i = 0; i < vecs; i++)
                gl.vertexAttribPointer(i, 4, gl.FLOAT, false, stride, first * stride + i * 16);
            if (other)
                gl.drawElementsInstanced(gl.TRIANGLES, other.count, gl.UNSIGNED_INT, 0, count);
            else
                gl.drawArraysInstanced(gl.TRIANGLES, 0, corners, count);
            gl.bindVertexArray(before);
        },
        update(next) {
            gl.bindBuffer(gl.ARRAY_BUFFER, buffer);
            gl.bufferData(gl.ARRAY_BUFFER, next, gl.DYNAMIC_DRAW);
            this.count = next.length / vecs / 4;
        },
        free() {
            gl.deleteBuffer(buffer);
            gl.deleteVertexArray(vao);
        },
    };
}

// Values: number, array (vec2-4 or vec4[]), or {tex}.
export function apply(gl, prog, uniforms) {
    gl.useProgram(prog.p);
    let unit = 0;
    for (const [name, v] of Object.entries(uniforms)) {
        const l = prog.loc[name];
        if (!l)
            continue;
        if (typeof v === 'number') {
            if (name === 'uN' || name === 'uSide')
                gl.uniform1i(l, v);
            else
                gl.uniform1f(l, v);
        } else if (v.tex) {
            gl.activeTexture(gl.TEXTURE0 + unit);
            gl.bindTexture(gl.TEXTURE_2D, v.tex);
            gl.uniform1i(l, unit++);
        } else if (v.length === 2) {
            gl.uniform2fv(l, v);
        } else if (v.length === 3) {
            gl.uniform3fv(l, v);
        } else {
            gl.uniform4fv(l, v);
        }
    }
}

// Draw one fullscreen pass.
export function pass(gl, prog, dst, uniforms, w = dst?.w, h = dst?.h) {
    gl.bindFramebuffer(gl.FRAMEBUFFER, dst ? dst.fb : null);
    gl.viewport(0, 0, w, h);
    apply(gl, prog, uniforms);
    gl.drawArrays(gl.TRIANGLES, 0, 3);
}

// Draw glowing points on top of what's there. Their light adds up.
export function sparks(gl, prog, dst, uniforms, count) {
    gl.bindFramebuffer(gl.FRAMEBUFFER, dst.fb);
    gl.viewport(0, 0, dst.w, dst.h);
    apply(gl, prog, uniforms);
    gl.enable(gl.BLEND);
    gl.blendFunc(gl.ONE, gl.ONE);
    gl.drawArrays(gl.POINTS, 0, count);
    gl.disable(gl.BLEND);
}
