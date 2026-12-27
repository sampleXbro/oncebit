#version 300 es
precision highp float;
precision highp sampler2DShadow;
in vec4 vLight;
in vec2 vSpot;
uniform sampler2DShadow uShadow;
uniform float uDark;
uniform vec2 uFloor;
uniform vec3 uTint;
out vec4 colour;
// Twelve places on a disc, turned differently at each point: soft, and the noise is too fine to see.
const vec2 DISC[12] = vec2[12](
  vec2(.204, .000), vec2(-.261, .239), vec2(.040, -.455), vec2(.329, .429), vec2(-.603, -.107), vec2(.571, -.363),
  vec2(-.191, .711), vec2(-.364, -.702), vec2(.791, .289), vec2(-.822, .339), vec2(.396, -.847), vec2(.293, .934));
void main() {
  vec3 p = vLight.xyz * .5 + .5;
  // The shadow fades out before the end of the wall and of the light.
  vec2 edge = 1. - smoothstep(.72, 1., max(abs(vSpot), abs(vLight.xy)));
  // The next section has round corners, and behind them the page has no shadow.
  float dark = uDark * edge.x * edge.y * smoothstep(0., uFloor.y, gl_FragCoord.y - uFloor.x);
  if (dark < .002) discard;
  float a = fract(52.9829189 * fract(dot(gl_FragCoord.xy, vec2(.06711056, .00583715)))) * 6.2831853, sum = 0.;
  mat2 turn = .075 * mat2(cos(a), sin(a), -sin(a), cos(a));
  for (int i = 0; i < 12; i++) sum += texture(uShadow, vec3(p.xy + turn * DISC[i], min(p.z, .999) - .003));
  colour = vec4(uTint, 1.) * (1. - sum / 12.) * dark;
}
