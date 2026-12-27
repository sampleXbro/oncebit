#version 300 es
// One cube, drawn once for each bit. Two shapes are computed, and uMix says how far the bits have flown from A to B.
precision highp float;
layout(location = 0) in vec3 aPoint;
layout(location = 1) in vec3 aNormal;
layout(location = 2) in vec4 aHome;
layout(location = 3) in vec4 aSeed;
uniform mat4 uView, uLight;
uniform mat3 uTurn[2];
uniform vec4 uSlot[2];
uniform vec3 uBody[2], uMark[2];
uniform int uKind[2];
uniform float uMix, uTime, uBite, uDepthOnly;
uniform vec4 uPointer, uPick;
uniform float uGroups[6];
out vec3 vNormal, vWorld, vColour;
out vec4 vLight;
out float vGlow;

const float TAU = 6.2831853, CELL = 1. / 26.;
const vec3 PINK = vec3(1., .045, .19);
struct Bit { vec3 at, size, colour; float glow; mat3 pose; };

vec3 drift(vec3 p, float t) {
  return vec3(sin(p.y * 7. + t) + sin(p.z * 5. - t * 1.3), sin(p.z * 6. + t * 1.1) + sin(p.x * 5. + t * .7), sin(p.x * 7. - t) + sin(p.y * 4. + t * .9)) * .5;
}
vec3 ball(vec2 s) {
  float z = s.x * 2. - 1., a = s.y * TAU, r = sqrt(1. - z * z);
  return vec3(r * cos(a), z, r * sin(a));
}
mat3 spin(vec3 axis, float a) {
  float c = cos(a), s = sin(a), k = 1. - c;
  return mat3(c + axis.x * axis.x * k, axis.y * axis.x * k + axis.z * s, axis.z * axis.x * k - axis.y * s,
    axis.x * axis.y * k - axis.z * s, c + axis.y * axis.y * k, axis.z * axis.y * k + axis.x * s,
    axis.x * axis.z * k + axis.y * s, axis.y * axis.z * k - axis.x * s, c + axis.z * axis.z * k);
}

// Loose bits that float around a shape.
Bit loose(Bit b, float near, float far) {
  float a = uTime * (.05 + .08 * aSeed.w) + aSeed.y * TAU, r = mix(near, far, aSeed.z);
  b.at = vec3(cos(a) * r, (aSeed.x - .5) * 1.25, sin(a) * r) + drift(aSeed.xyz * 3., uTime * .4) * .03;
  b.size = vec3(CELL * (.2 + .5 * aSeed.w * aSeed.w)) * step(.45, aSeed.x * .4 + aSeed.z * .6);
  return b;
}

// aHome.w: 0 stays, 1 is bitten off, 2 is the bit that remembers, 3 is loose.
Bit logo(Bit b, vec3 mark) {
  if (aHome.w > 2.5) return loose(b, .62, 1.);
  b.at = aHome.xyz;
  if (aHome.w > 1.5) { b.colour = mark; b.at += vec3(.03, .03, .0) * uBite; }
  else if (aHome.w > .5) {
    float go = clamp(uBite * 1.35 - aSeed.x * .35, 0., 1.), out_ = 1. - pow(1. - go, 3.);
    vec3 way = normalize(aHome.xyz - vec3(.12, .12, 0.) + (aSeed.yzw - .5) * vec3(.5, .5, 1.3));
    b.at += way * out_ * (.16 + .62 * aSeed.y) + drift(aSeed.xyz * 4., uTime * .5) * .035 * go;
    b.size *= mix(1., .25 + .6 * aSeed.w, out_);
  }
  return b;
}
// A failure: an uneasy ball that never comes to rest.
Bit fail(Bit b) {
  vec3 n = ball(aSeed.xy);
  float beat = pow(.5 + .5 * sin(uTime * 2.2), 6.), noise = dot(drift(n * 1.7, uTime * 1.4), n);
  b.at = n * (.27 + .13 * noise + .05 * beat * aSeed.z + .16 * step(.93, aSeed.w) * (1. + beat));
  b.size *= .45 + .95 * aSeed.z;
  b.colour = mix(b.colour, PINK, smoothstep(-.35, .5, noise));
  b.glow = .5 * smoothstep(.1, .8, noise);
  return b;
}
// One rule: all bits packed into a cube. With open = 1 its layers float apart.
Bit rule(Bit b, float open) {
  int i = gl_InstanceID;
  vec3 c = vec3(i % 13, (i / 13) % 13, i / 169) - 6.;
  float layer = c.y / 6.;
  b.pose = spin(vec3(0., 1., 0.), open * (layer * .8 + .25 * sin(uTime * .5 + layer * 2.)));
  b.at = b.pose * (c * .046);
  b.at.y *= 1. + open * .62;
  b.size = vec3(.0438);
  return b;
}
// The same rule in the middle and at five places around it.
Bit copies(Bit b, vec3 mark) {
  int group = gl_InstanceID / 343, i = gl_InstanceID % 343;
  if (group > 5) return loose(b, .3, .7);
  vec3 c = (vec3(i % 7, (i / 7) % 7, i / 49) - 3.) / 7.;
  float a = float(group - 1) / 5. * TAU + uTime * .16, big = group == 0 ? .27 : .15;
  vec3 middle = group == 0 ? vec3(0.) : vec3(cos(a) * .43, sin(uTime * .8 + float(group) * 1.9) * .035, sin(a) * .43);
  b.pose = spin(normalize(vec3(.3, 1., .2)), uTime * (group == 0 ? .25 : -.5) + float(group));
  float chosen = group == 0 ? 1. : uGroups[group];
  big *= group == 0 ? 1. : 1. + .4 * chosen;
  b.at = middle + b.pose * c * big;
  b.size = vec3(big / 7. * .95);
  b.colour = mix(b.colour, mark, chosen);
  b.glow = .12 * chosen;
  return b;
}
// Hundreds of rules as a floor. Only the one that fits stands up.
Bit field(Bit b, vec3 mark) {
  vec2 c = vec2(gl_InstanceID % 47, gl_InstanceID / 47) - 23.;
  float far = length(c) / 23., d = length(c - uPick.xy), away = d - uPick.w * 15., ring = exp(-away * away * .16 - uPick.w * .8);
  float step_ = 1. / 47., rise = d < .5 ? uPick.z : 0.;
  b.size = vec3(step_ * .74) * (1. - smoothstep(.9, 1.04, far));
  b.at = vec3(c.x * step_, 0., c.y * step_);
  float high = .009 * sin(c.x * .45 + uTime) + .009 * sin(c.y * .5 - uTime * .8) + ring * .06;
  b.size.y += rise * .22;
  b.at.y = high + rise * .11;
  b.colour = mix(b.colour, mark, max(rise, ring * .55));
  b.glow = rise * .55 + ring * .1;
  return b;
}
// Two branches run into one.
Bit merge(Bit b, vec3 mark) {
  float u = fract(aSeed.x + uTime * .035), side = aSeed.y < .5 ? -1. : 1., apart = 1. - smoothstep(.18, .62, u);
  float a = u * 16. + aSeed.z * TAU + uTime * .3, r = .036 + .026 * aSeed.w * (1. + apart);
  b.at = vec3(u * 1.2 - .6, side * .155 * apart + cos(a) * r, sin(a) * r + side * .06 * apart);
  b.size = vec3(CELL * (.22 + .36 * aSeed.w)) * smoothstep(0., .07, u) * (1. - smoothstep(.93, 1., u));
  if (side > 0.) b.colour = mark;
  return b;
}
// A padlock that stays open.
Bit lock(Bit b, vec3 mark) {
  int i = gl_InstanceID;
  if (i < 1105) {
    b.at = vec3(float(i % 17) - 8., float((i / 17) % 13) - 6., float(i / 221) - 2.) * .036 - vec3(0., .2, 0.);
    b.size = vec3(.0343);
    return b;
  }
  i -= 1105;
  float u = float(i / 14) / 77., round_ = float(i % 14) / 14. * TAU, bend = .19;
  vec2 way = vec2(0., 1.), at = vec2(-bend, 0.);
  if (u < .28) at.y = mix(-.12, .17, u / .28);
  else if (u > .86) at = vec2(bend, mix(.03, .17, (1. - u) / .14));
  else { float a = 3.14159 * (1. - (u - .28) / .58); at = vec2(cos(a), sin(a)) * bend + vec2(0., .17); way = vec2(-sin(a), cos(a)); }
  vec3 p = vec3(at, 0.) + (vec3(-way.y, way.x, 0.) * cos(round_) + vec3(0., 0., 1.) * sin(round_)) * .034;
  mat3 swing = spin(vec3(0., 1., 0.), .42 + .2 * sin(uTime * .9));
  b.at = swing * (p + vec3(bend, 0., 0.)) + vec3(-bend, .13, 0.);
  b.pose = swing;
  b.size = vec3(.0215);
  b.colour = mark;
  return b;
}
// One line that runs down beside the steps.
Bit line(Bit b) {
  float u = fract(aSeed.x + uTime * .02);
  b.at = vec3((aSeed.z - .5) * .012, .5 - u, (aSeed.w - .5) * .012);
  b.size = vec3(.008 + .008 * aSeed.y) * step(.86, aSeed.w) * smoothstep(0., .03, u) * (1. - smoothstep(.97, 1., u));
  return b;
}

Bit place(int k) {
  Bit b = Bit(vec3(0.), vec3(CELL * .955), uBody[k], 0., mat3(1.));
  int kind = uKind[k];
  if (kind == 0) { b.at = ball(aSeed.xy) * (1.1 + aSeed.z * 1.4); b.size *= .2; }
  else if (kind == 1) b = logo(b, uMark[k]);
  else if (kind == 2) b = fail(b);
  else if (kind == 3) b = rule(b, 0.);
  else if (kind == 4) b = rule(b, 1.);
  else if (kind == 5) b = field(b, uMark[k]);
  else if (kind == 6) b = copies(b, uMark[k]);
  else if (kind == 7) b = merge(b, uMark[k]);
  else if (kind == 8) b = line(b);
  else b = lock(b, uMark[k]);
  return b;
}
vec3 stretch(vec3 size) {
  float s = min(size.x, min(size.y, size.z));
  return aPoint * s + sign(aPoint) * (size - s) * .5;
}

void main() {
  Bit a = place(0), b = place(1);
  float e = clamp(uMix * 1.55 - aSeed.w * .55, 0., 1.);
  e = e * e * e * (e * (e * 6. - 15.) + 10.);
  float air = sin(e * 3.14159);
  mat3 tumble = spin(normalize(aSeed.xyz - .5 + 1e-3), air * 3.5 * (aSeed.x - .3));
  vec3 shapeA = uTurn[0] * a.at * uSlot[0].w + uSlot[0].xyz, shapeB = uTurn[1] * b.at * uSlot[1].w + uSlot[1].xyz;
  vec3 world = mix(shapeA, shapeB, e);
  world += (ball(aSeed.zy) * .22 + drift(aSeed.xyz * 5., uTime * .3) * .1) * air * mix(uSlot[0].w, uSlot[1].w, e);
  vec3 edgeA = stretch(a.size) * uSlot[0].w, edgeB = stretch(b.size) * uSlot[1].w;
  mat3 poseA = uTurn[0] * a.pose, poseB = uTurn[1] * b.pose;
  vec3 edge = mix(poseA * edgeA, poseB * edgeB, e);
  edge *= mix(length(edgeA), length(edgeB), e) / max(length(edge), 1e-4);
  vec2 off = world.xy - uPointer.xy;
  float push = exp(-dot(off, off) / (uPointer.z * uPointer.z)) * uPointer.w;
  world += vec3(normalize(off + 1e-3) * .35, .8) * push * uPointer.z * (.35 + aSeed.z * .65);
  tumble = spin(normalize(aSeed.zxy - .5 + 1e-3), push * 1.6) * tumble;
  world += tumble * edge;
  vWorld = world;
  vNormal = tumble * normalize(mix(poseA * aNormal, poseB * aNormal, e));
  vColour = mix(a.colour, b.colour, e);
  vGlow = mix(a.glow, b.glow, e);
  vLight = uLight * vec4(world, 1.);
  gl_Position = uDepthOnly > .5 ? vLight : uView * vec4(world, 1.);
}
