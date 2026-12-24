struct Light { p:vec4f, c:vec4f };
struct Globals {
    vp:mat4x4f, inverse:mat4x4f, light:mat4x4f, gun:mat4x4f,
    eye_time:vec4f, sun:vec4f, status:vec4f, params:vec4f,
    horizon:vec4f, aurora:vec4f, frost:vec4f,
    lights:array<Light,18>
};
@group(0) @binding(0) var<uniform> g:Globals;
struct Screen { @builtin(position) pos:vec4f, @location(0) uv:vec2f };
@vertex fn vs_full(@builtin(vertex_index) i:u32) -> Screen {
    let uv=vec2f(f32((i<<1u)&2u),f32(i&2u));
    var out:Screen;
    out.uv=uv;
    out.pos=vec4f(uv*vec2f(2,-2)+vec2f(-1,1),1.,1.);
    return out;
}
fn hash2(p:vec2f)->f32 {
    var v=fract(vec3f(p.xyx)*0.1031);
    v+=dot(v,v.yzx+33.33);
    return fract((v.x+v.y)*v.z);
}
