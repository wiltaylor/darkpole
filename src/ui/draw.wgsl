@group(0) @binding(0) var atlas:texture_2d<f32>;
@group(0) @binding(1) var paper:texture_2d<f32>;
@group(0) @binding(2) var linear_sampler:sampler;
struct V {
    @builtin(position) p:vec4f,
    @location(0) uv:vec2f,
    @location(1) c:vec4f,
    @location(2) @interpolate(flat) mode:u32,
};
@vertex fn vertex(@location(0) pos:vec2f,@location(1) uv:vec2f,@location(2) c:vec4f,@location(3) mode:u32)->V {
    var v:V;
    v.p=vec4f(pos*vec2f(2.,-2.)+vec2f(-1.,1.),0.,1.);
    v.uv=uv;
    v.c=c;
    v.mode=mode;
    return v;
}
fn hash(p:vec2f)->f32{
    var a=fract(vec3f(p.xyx)*0.1031);
    a+=dot(a,a.zxy+31.23);
    return fract((a.x+a.y)*a.z);
}
fn paint(s:V)->vec4f {
    var c=s.c;
    if s.mode==1u || s.mode==3u {
        let coverage=textureSampleLevel(atlas,linear_sampler,s.uv,0.).r;
        c.a*=coverage;
        if s.mode==3u {
            let q=s.p.xy;
            let wear=hash(floor(q*0.19))*0.11+hash(q)*0.19;
            c=vec4f(c.rgb*(1.07-wear),c.a);
            if hash(vec2f(q.x*0.4,q.y))>0.981 {c.a*=0.14;}
        }
    }else if s.mode==2u{
        let color=textureSampleLevel(paper,linear_sampler,clamp(s.uv,vec2f(0.),vec2f(1.)),0.).rgb;
        c=vec4f(c.rgb*color,c.a);
    }else if s.mode==4u{
        c=vec4f(c.rgb+(hash(s.p.xy)-0.5)*0.038,c.a);
    }
    return c;
}
@fragment fn fragment(s:V)->@location(0) vec4f{
    let c=paint(s);
    return vec4f(pow(max(c.rgb,vec3f(0.)),vec3f(2.2)),c.a);
}
@fragment fn display_linear(s:V)->@location(0) vec4f{return paint(s);}
