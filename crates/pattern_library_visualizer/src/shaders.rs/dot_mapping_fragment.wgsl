#import bevy_sprite::mesh2d_vertex_output::VertexOutput

@group(2) @binding(0)
var texture: texture_2d<f32>;
@group(2) @binding(1)
var texture_sampler: sampler;

@group(2) @binding(2)
var<uniform> color: vec4<f32>;

@fragment
fn fragment(mesh: VertexOutput) -> @location(0) vec4<f32> {
    let gray_sample = textureSample(texture, texture_sampler, mesh.uv);

    // Usa il valore di grigio come intensità per il colore target
    let intensity = gray_sample.r; // Assume R=G=B per grayscale

    return vec4<f32>(color.rgb * intensity, gray_sample.a * color.a);
}
