// Draws one picture: first the shadows, then the wall behind, then the bits.
import { homes, seeds } from './bits.js'
import { camera, cube, lamp, unit } from './math.js'

const SHADOW = 1536
export const LAMP = unit([-0.52, 0.72, 0.62])

function program(gl, vertex, fragment) {
  const made = gl.createProgram()
  for (const [kind, text] of [[gl.VERTEX_SHADER, vertex], [gl.FRAGMENT_SHADER, fragment]]) {
    const shader = gl.createShader(kind)
    gl.shaderSource(shader, text)
    gl.compileShader(shader)
    gl.attachShader(made, shader)
  }
  gl.linkProgram(made)
  if (!gl.getProgramParameter(made, gl.LINK_STATUS)) throw new Error(gl.getAttachedShaders(made).map(shader => gl.getShaderInfoLog(shader)).join('') + gl.getProgramInfoLog(made))
  const places = {}
  for (let i = 0; i < gl.getProgramParameter(made, gl.ACTIVE_UNIFORMS); i++) {
    const { name } = gl.getActiveUniform(made, i)
    places[name.replace('[0]', '')] = gl.getUniformLocation(made, name)
  }
  return { made, places }
}

export function painter(gl, shaders) {
  const bits = program(gl, shaders['bits.vert'], shaders['bits.frag']), wall = program(gl, shaders['wall.vert'], shaders['wall.frag'])
  const shape = cube(), places = homes(), count = places.length / 4
  const all = gl.createVertexArray(), nothing = gl.createVertexArray()
  gl.bindVertexArray(all)
  const load = (data, ...parts) => {
    gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer())
    gl.bufferData(gl.ARRAY_BUFFER, data, gl.STATIC_DRAW)
    for (const [index, size, stride, start, each] of parts) {
      gl.enableVertexAttribArray(index)
      gl.vertexAttribPointer(index, size, gl.FLOAT, false, stride, start)
      gl.vertexAttribDivisor(index, each)
    }
  }
  load(shape, [0, 3, 24, 0, 0], [1, 3, 24, 12, 0])
  load(places, [2, 4, 0, 0, 1])
  load(seeds(count), [3, 4, 0, 0, 1])

  const shadow = gl.createTexture(), dark = gl.createFramebuffer()
  gl.bindTexture(gl.TEXTURE_2D, shadow)
  gl.texImage2D(gl.TEXTURE_2D, 0, gl.DEPTH_COMPONENT24, SHADOW, SHADOW, 0, gl.DEPTH_COMPONENT, gl.UNSIGNED_INT, null)
  for (const [name, value] of [['MIN_FILTER', gl.LINEAR], ['MAG_FILTER', gl.LINEAR], ['WRAP_S', gl.CLAMP_TO_EDGE], ['WRAP_T', gl.CLAMP_TO_EDGE], ['COMPARE_MODE', gl.COMPARE_REF_TO_TEXTURE], ['COMPARE_FUNC', gl.LEQUAL]]) gl.texParameteri(gl.TEXTURE_2D, gl[`TEXTURE_${name}`], value)
  gl.bindFramebuffer(gl.FRAMEBUFFER, dark)
  gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.DEPTH_ATTACHMENT, gl.TEXTURE_2D, shadow, 0)
  gl.enable(gl.CULL_FACE)
  gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA)

  /** `view` holds the size of the window, the two shapes with their places, and the look of the light. */
  return view => {
    const { width, height, ratio, far, a, b, look } = view, reach = look.reach
    const seen = camera(width, height, far), lit = lamp(LAMP, look.middle, reach)
    const set = ({ made, places: at }, values) => {
      gl.useProgram(made)
      for (const [name, [kind, ...value]] of Object.entries(values)) if (at[name]) gl[`uniform${kind}`](at[name], ...value)
    }
    set(bits, {
      uView: ['Matrix4fv', false, seen], uLight: ['Matrix4fv', false, lit], uTurn: ['Matrix3fv', false, [...a.turn, ...b.turn]],
      uSlot: ['4fv', [...a.slot, ...b.slot]], uKind: ['1iv', [a.kind, b.kind]], uBody: ['3fv', [...a.body, ...b.body]], uMark: ['3fv', [...a.mark, ...b.mark]],
      uMix: ['1f', view.mix], uTime: ['1f', view.time], uBite: ['1f', view.bite], uPointer: ['4fv', view.pointer], uPick: ['4fv', view.pick], uGroups: ['1fv', view.groups],
      uLamp: ['3fv', LAMP], uEye: ['3f', 0, 0, far], uGround: ['3fv', look.ground], uSky: ['3fv', look.sky], uShadow: ['1i', 0], uDepthOnly: ['1f', 1],
    })
    gl.bindVertexArray(all)
    gl.enable(gl.DEPTH_TEST)
    gl.disable(gl.BLEND)
    gl.bindTexture(gl.TEXTURE_2D, null)
    gl.bindFramebuffer(gl.FRAMEBUFFER, dark)
    gl.viewport(0, 0, SHADOW, SHADOW)
    gl.clear(gl.DEPTH_BUFFER_BIT)
    gl.drawArraysInstanced(gl.TRIANGLES, 0, shape.length / 6, count)

    gl.bindFramebuffer(gl.FRAMEBUFFER, null)
    gl.viewport(0, 0, width * ratio, height * ratio)
    gl.clearColor(0, 0, 0, 0)
    gl.clear(gl.COLOR_BUFFER_BIT | gl.DEPTH_BUFFER_BIT)
    gl.bindTexture(gl.TEXTURE_2D, shadow)
    for (const { box, tone } of look.pages) {
      if (!tone.shadow) continue
      // A shadow stays on the section that it falls on.
      gl.enable(gl.SCISSOR_TEST)
      gl.scissor(0, Math.round((height - box.bottom) * ratio), width * ratio, Math.max(0, Math.round((box.bottom - box.top) * ratio)))
      set(wall, { uView: ['Matrix4fv', false, seen], uLight: ['Matrix4fv', false, lit], uWall: ['4f', look.middle[0], look.middle[1], look.middle[2] - look.back, reach], uTint: ['3fv', tone.tint], uDark: ['1f', tone.shadow], uFloor: ['2f', (height - box.bottom) * ratio, 70 * ratio], uShadow: ['1i', 0] })
      gl.bindVertexArray(nothing)
      gl.disable(gl.DEPTH_TEST)
      gl.disable(gl.CULL_FACE)
      gl.enable(gl.BLEND)
      gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4)
      gl.enable(gl.CULL_FACE)
      gl.disable(gl.BLEND)
      gl.enable(gl.DEPTH_TEST)
      gl.disable(gl.SCISSOR_TEST)
    }
    set(bits, { uDepthOnly: ['1f', 0] })
    gl.bindVertexArray(all)
    gl.drawArraysInstanced(gl.TRIANGLES, 0, shape.length / 6, count)
  }
}
