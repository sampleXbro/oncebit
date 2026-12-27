#version 300 es
// The page behind the bits. It is only drawn where a shadow falls on it.
precision highp float;
uniform mat4 uView, uLight;
uniform vec4 uWall;
out vec4 vLight;
out vec2 vSpot;
void main() {
  vec2 p = vec2(gl_VertexID & 1, gl_VertexID >> 1) * 2. - 1.;
  vec4 world = vec4(uWall.xy + p * uWall.w * 1.6, uWall.z, 1.);
  vSpot = p;
  vLight = uLight * world;
  gl_Position = uView * world;
}
