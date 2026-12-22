@group(1) @binding(0) var source:texture_2d<f32>;
@group(1) @binding(1) var smp:sampler;
@group(1) @binding(2) var glow:texture_2d<f32>;
fn pixel(uv:vec2f)->vec3f {return textureSampleLevel(source,smp,uv,0.).rgb;}
fn bloom(uv:vec2f)->vec3f {return textureSampleLevel(glow,smp,uv,0.).rgb;}
@fragment fn fs_bloom(s:Screen)->@location(0) vec4f{
    let texel=1./g.params.xy;
    var sum=vec3f(0.);
    for(var y=-2;y<=2;y++){
        for(var x=-2;x<=2;x++){
            let c=pixel(s.uv+vec2f(f32(x),f32(y))*texel*1.68);
            sum+=max(c-0.65,vec3f(0.))*0.04;
        }
    }
    return vec4f(sum,1.);
}
fn distance_at(uv:vec2f)->f32 {
    let p=vec2i(clamp(uv*g.params.xy,vec2f(0.),g.params.xy-1.));
    return textureLoad(source,p,0).a;
}
fn luma(c:vec3f)->f32{return dot(c,vec3f(0.26,0.59,0.15));}
// Trace contrast in perceptual space so a brazier does not overwhelm
// the darker edges beside it. The interface is drawn after this pass.
fn intensity(rgb:vec3f)->f32{
    let l=max(luma(rgb),0.);
    return sqrt(l/(0.16+l));
}
fn along_edge(start:vec2f,step_uv:vec2f,level:f32,threshold:f32)->vec2f{
    var reach=1.;
    var difference=0.;
    for(var i=0;i<5;i++){
        difference=intensity(pixel(start+reach*step_uv))-level;
        if abs(difference)>=threshold { break; }
        reach+=1.+0.38*f32(i);
    }
    return vec2f(reach,difference);
}
fn antialias(uv:vec2f,texel:vec2f)->vec3f{
    let center=pixel(uv);
    let c=intensity(center);
    let u=vec2f(texel.x,0.);
    let v=vec2f(0.,texel.y);
    let n=intensity(pixel(uv-v));
    let w=intensity(pixel(uv-u));
    let e=intensity(pixel(uv+u));
    let s=intensity(pixel(uv+v));
    let lo=min(c,min(min(n,s),min(w,e)));
    let hi=max(c,max(max(n,s),max(w,e)));
    let span=hi-lo;
    if span<max(0.035,hi*0.094){return center;}
    if g.params.w<0.55{
        return mix(center,(pixel(uv-v)+pixel(uv+v)+pixel(uv-u)+pixel(uv+u))*0.25,0.21);
    }
    let nw=intensity(pixel(uv-u-v));
    let ne=intensity(pixel(uv+u-v));
    let sw=intensity(pixel(uv-u+v));
    let se=intensity(pixel(uv+u+v));
    // Follow the dominant edge and shift toward its steeper neighbour.
    let h=abs(nw+sw-2.*w)+2.*abs(n+s-2.*c)+abs(ne+se-2.*e);
    let k=abs(nw+ne-2.*n)+2.*abs(w+e-2.*c)+abs(sw+se-2.*s);
    let horiz=h>k;
    let along=select(v,u,horiz);
    let a=select(w,n,horiz);
    let b=select(e,s,horiz);
    let positive=abs(c-a)<abs(c-b);
    let across=select(u,v,horiz)*select(-1.,1.,positive);
    let other=select(a,b,positive);
    let half_level=(c+other)*0.5;
    let cut=abs(c-other)*0.237;
    let edge=uv+0.5*across;
    let left=along_edge(edge,-along,half_level,cut);
    let right=along_edge(edge,along,half_level,cut);
    let near=select(left,right,right.x<left.x);
    let offset=select(0.,0.5-near.x/(left.x+right.x),near.y*(c-half_level)<0.);
    // Smooth isolated subpixel details without softening long straight lines.
    let avg=(2.*(w+n+e+s)+nw+ne+sw+se)/12.;
    let subpixel=smoothstep(0.245,0.84,abs(c-avg)/span);
    let shift=max(offset,0.42*subpixel*subpixel);
    if shift<0.001 { return center; }
    // Filter the perceived brightness of incandescent foreground edges
    // without spreading their HDR energy into dark silhouettes.
    let neighbour=pixel(uv+across);
    let l=sqrt(max(vec3f(0.),center)/(0.32+max(vec3f(0.),center)));
    let r=sqrt(max(vec3f(0.),neighbour)/(0.32+max(vec3f(0.),neighbour)));
    let result=mix(l,r,shift);
    let a2=result*result;
    return 0.32*a2/max(vec3f(0.0001),1.-a2);
}
fn film(s:Screen)->vec3f{
    let uv=s.uv;
    let v=uv*2.-1.;
    let texel=1./g.params.xy;
    let d=distance_at(uv);
    var c=antialias(uv,texel);
    var emission=bloom(uv)*0.31;
    var occlusion=0.;
    let r=clamp(0.16*g.params.y/d,3.,27.);
    for(var i=0;i<10;i++){
        let u=f32(i)*2.39996;
        let offset=vec2f(cos(u),sin(u))*texel*(0.3+0.076*f32(i));
        emission+=bloom(uv+offset*21.)*0.067;
        if d>0.12 && d<49. && g.params.w>0.55{
            let diff=d-distance_at(uv+r*offset);
            occlusion+=smoothstep(0.023,0.18,diff)*(1.-smoothstep(0.24,1.34,diff))*0.066;
        }
    }
    c*=1.-occlusion;
    c+=0.27*emission;
    let dist=dot(v,v);
    c*=1.-0.64*smoothstep(0.09,2.08,dist);
    c*=g.params.z;
    c=max(c-vec3f(0.002,0.003,0.004),vec3f(0.));
    c=c*(1.47*c+0.313)/(c*(1.39*c+0.595)+0.179);
    let hurt=g.status.x+0.31*g.status.y;
    c=mix(c,vec3f(0.42,0.002,0.),clamp(hurt*(dist*0.89+0.08),0.,0.92));
    let noise=hash2(s.pos.xy+floor(g.eye_time.w*29.));
    c+=vec3f((noise-0.5)*0.037)*(sqrt(max(0.,luma(c)))+0.021);
    return clamp(c,vec3f(0.),vec3f(1.));
}
@fragment fn fs_post(s:Screen)->@location(0) vec4f{return vec4f(film(s),1.);}
@fragment fn fs_unorm(s:Screen)->@location(0) vec4f{return vec4f(pow(film(s),vec3f(0.4545)),1.);}
