struct Uniforms {
  // Normalized [0, 1] UV coordinates relative to the ThemeReveal container.
  origin: vec2f,
}

fn shade(uv: vec2f) -> vec4f {
  let size = max(nsh.size, vec2f(1.0));
  let origin = clamp(uniforms.origin, vec2f(0.0), vec2f(1.0)) * size;
  let corner = vec2f(
    max(origin.x, size.x - origin.x),
    max(origin.y, size.y - origin.y),
  );
  let feather = 2.0;
  let t = clamp(nsh.progress, 0.0, 1.0);
  let eased = 1.0 - pow(1.0 - t, 3.0);
  let radius = mix(-feather, length(corner) + feather + 1.0, eased);
  let distance = length(uv * size - origin);
  let reveal = 1.0 - smoothstep(radius - feather, radius + feather, distance);
  return mix(sample_from(uv), sample_to(uv), reveal);
}