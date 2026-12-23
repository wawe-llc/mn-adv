#import bevy_sprite::mesh2d_vertex_output::VertexOutput
struct Uniforms {
 rect:vec4<f32>, flags:vec4<f32>, eye_box:array<vec4<f32>,2>,
 eye_top:array<vec4<f32>,12>,eye_bot:array<vec4<f32>,12>,eye_state:array<vec4<f32>,2>,
 mouth:vec4<f32>,mouth_state:vec4<f32>,cheeks:vec4<f32>,
};
@group(#{MATERIAL_BIND_GROUP}) @binding(0) var<uniform> u:Uniforms;
@group(#{MATERIAL_BIND_GROUP}) @binding(1) var tex:texture_2d<f32>;
@group(#{MATERIAL_BIND_GROUP}) @binding(2) var samp:sampler;
fn crv(e:u32,top:bool,x:f32)->f32 {
 let f=clamp(x,0.,1.)*23.;let i=min(u32(floor(f)),22u);let t=f-f32(i);let k=e*24u+i;
 if top {return mix(u.eye_top[k/4u][k%4u],u.eye_top[(k+1u)/4u][(k+1u)%4u],t);}
 return mix(u.eye_bot[k/4u][k%4u],u.eye_bot[(k+1u)/4u][(k+1u)%4u],t);
}
fn lids_raw(e:u32,x:f32)->vec2<f32>{let v=clamp(x,0.,1.);let st=u.eye_state[e];let top=crv(e,true,v);let bot=crv(e,false,v);let b=1.-st.x;let h=crv(e,false,0.5)-crv(e,true,0.5);let arc=mix(crv(e,true,0.),crv(e,true,1.),v)-0.3*h*4.*v*(1.-v);let closed=max(top,bot+1.+(arc-bot-1.)*st.y);return vec2((closed-top)*max(b,-0.07),select(0.,(closed-bot)*b*st.y,b>0.));}
fn lids(e:u32,x:f32,top:f32,bot:f32)->vec2<f32>{let d=5./(u.eye_box[e].y-u.eye_box[e].x);let raw=lids_raw(e,x);let delta=(lids_raw(e,x-2.*d)+2.*lids_raw(e,x-d)+3.*raw+2.*lids_raw(e,x+d)+lids_raw(e,x+2.*d))/9.;return vec2(top+max(delta.x,raw.x),bot+min(delta.y,raw.y));}
fn tex_at(p:vec2<f32>)->vec4<f32>{return textureSampleLevel(tex,samp,(p-u.rect.xy)/u.rect.zw,0.);}
fn eyeball(e:u32,p:vec2<f32>)->vec4<f32>{let box=u.eye_box[e];let st=u.eye_state[e];let x=clamp((p.x-box.x)/(box.y-box.x),0.,1.);let top=crv(e,true,x);let bot=crv(e,false,x);let l=lids(e,x,top,bot);let v=clamp((p.y-top)/max(bot-top,1.),0.,1.);let w=sqrt(4.*x*(1.-x))*sqrt(4.*v*(1.-v));return tex_at(p-st.zw*w)*smoothstep(l.x-1.,l.x+0.5,p.y)*(1.-smoothstep(l.y-0.9,l.y+0.6,p.y));}
fn mouth(p:vec2<f32>,base:vec4<f32>)->vec4<f32>{let open=u.mouth_state.x;if open<0.01{return base;}let d=vec2(cos(u.mouth.z),sin(u.mouth.z));let n=vec2(-d.y,d.x);let r=p-u.mouth.xy;let s=dot(r,d)/u.mouth.w;let t=dot(r,n);let form=u.mouth_state.y;let wf=mix(0.78,0.46,clamp(form*0.5+0.5,0.,1.));let k=1.-(s/wf)*(s/wf);if k<=0.{return base;}let line=u.mouth_state.z*(1.-s*s);let hk=pow(k,mix(0.55,0.85,clamp(form,0.,1.)));let h=mix(20.,26.,clamp(form,0.,1.));let up=line-0.6-open*2.5*hk;let lo=line+open*h*hk;let cov=smoothstep(-0.7,0.7,t-up)*smoothstep(-0.7,0.7,lo-t);if cov<=0.{return base;}let tv=clamp((t-up)/max(lo-up,1.),0.,1.);var col=mix(vec3(0.24,0.05,0.08),vec3(0.48,0.15,0.19),tv);let tongue=smoothstep(0.5,0.78,tv)*(1.-smoothstep(0.45,0.8,abs(s)/wf));col=mix(col,vec3(0.86,0.44,0.47),tongue*0.9);let teeth=(1.-smoothstep(0.12,0.22,tv))*smoothstep(0.25,0.45,open)*(1.-smoothstep(0.55,0.85,abs(s)/wf));col=mix(col,vec3(0.99,0.96,0.94),teeth);let rim=1.-smoothstep(0.6,1.8,lo-t);col=mix(col,vec3(0.36,0.09,0.11),rim*0.85);return vec4(mix(base.rgb,col,cov),1.);}
fn srgb_to_linear(c:vec3<f32>)->vec3<f32>{return select(pow((c+vec3(0.055))/1.055,vec3(2.4)),c/12.92,c<=vec3(0.04045));}
@fragment fn fragment(in:VertexOutput)->@location(0) vec4<f32>{let p=u.rect.xy+in.uv*u.rect.zw;var c=tex_at(p);let face=u32(u.flags.x);
 if face==1u{c=mouth(p,c);let a=(p-u.cheeks.xy)/vec2(48.,22.);let b=(p-u.cheeks.zw)/vec2(40.,20.);let blush=exp(-dot(a,a))+exp(-dot(b,b));c=vec4(mix(c.rgb,c.rgb*vec3(1.,0.62,0.64),clamp(blush*u.flags.z*0.55,0.,1.)*c.a),c.a);}else if face>=2u{c=eyeball(face-2u,p);}
 if c.a<=0.00001||u.flags.y<=0.00001{discard;}
 return vec4(srgb_to_linear(clamp(c.rgb/c.a,vec3(0.),vec3(1.))),c.a*u.flags.y);
}
