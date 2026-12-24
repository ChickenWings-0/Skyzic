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
    gl.bindVertexArray(gl.createVertexArray());
    return gl;
}

export function program(gl, frag, name, vert = VERT) {
    const p = gl.createProgram();
    for (const [type, src] of [[gl.VERTEX_SHADER, vert], [gl.FRAGMENT_SHADER, frag]]) {
        const s = gl.createShader(type);
        gl.shaderSource(s, src);
        gl.compileShader(s);
        if (!gl.getShaderParameter(s, gl.COMPILE_STATUS))
            throw new Error(`${name}: ${gl.getShaderInfoLog(s)}`);
        gl.attachShader(p, s);
    }
    gl.linkProgram(p);
    if (!gl.getProgramParameter(p, gl.LINK_STATUS))
        throw new Error(`${name}: ${gl.getProgramInfoLog(p)}`);
    const loc = {};
    const n = gl.getProgramParameter(p, gl.ACTIVE_UNIFORMS);
    for (let i = 0; i < n; i++) {
        const { name: u } = gl.getActiveUniform(p, i);
        loc[u.replace('[0]', '')] = gl.getUniformLocation(p, u);
    }
    return { p, loc };
}

export function target(gl, w, h) {
    const tex = gl.createTexture();
    gl.bindTexture(gl.TEXTURE_2D, tex);
    gl.texStorage2D(gl.TEXTURE_2D, 1, gl.RGBA16F, w, h);
    for (const [k, v] of [
        [gl.TEXTURE_MIN_FILTER, gl.LINEAR], [gl.TEXTURE_MAG_FILTER, gl.LINEAR],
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
}

// Values: number, array (vec2-4 or vec4[]), or {tex}.
function apply(gl, prog, uniforms) {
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
