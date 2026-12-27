#version 300 es
// A studio: one large lamp from the upper left, a light strip on the right, and the colour of the page from below.
precision highp float;
precision highp sampler2DShadow;
in vec3 vNormal, vWorld, vColour;
in vec4 vLight;
in float vGlow;
uniform sampler2DShadow uShadow;
uniform vec3 uLamp, uEye, uGround, uSky;
uniform float uDepthOnly;
out vec4 colour;

float lit() {
  vec3 p = vLight.xyz * .5 + .5;
  if (any(lessThan(p, vec3(0.))) || any(greaterThan(p, vec3(1.)))) return 1.;
  float sum = 0.;
  for (int x = -1; x <= 1; x++) for (int y = -1; y <= 1; y++) sum += texture(uShadow, vec3(p.xy + vec2(x, y) * .0011, p.z - .0022));
  return sum / 9.;
}
vec3 room(vec3 d) {
  vec3 c = mix(uGround, uSky, smoothstep(-.6, .8, d.y));
  c += 2.6 * smoothstep(.8, .93, dot(d, uLamp));
  return c + 1.1 * (1. - smoothstep(.05, .16, abs(d.x - .72))) * smoothstep(-.7, .2, d.y);
}
void main() {
  if (uDepthOnly > .5) { colour = vec4(1.); return; }
  vec3 n = normalize(vNormal), eye = normalize(uEye - vWorld);
  float light = max(dot(n, uLamp), 0.) * lit(), rim = pow(clamp(1. - dot(n, eye), 0., 1.), 5.);
  vec3 around = mix(uGround, uSky, n.y * .5 + .5);
  vec3 c = vColour * (around * .75 + light * 1.55);
  c += room(reflect(-eye, n)) * (.05 * dot(vColour, vec3(.3, .6, .1)) + .004 + .5 * rim * max(vColour.r, .25)) * mix(.35, 1., lit());
  c += vColour * vGlow * 1.6;
  c = c / (1. + max(c - .8, 0.) * .55);
  colour = vec4(pow(c, vec3(1. / 2.2)), 1.);
}
