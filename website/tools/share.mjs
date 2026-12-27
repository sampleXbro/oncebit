// The picture that a shared link shows, 1200 x 630: the first view of the home page, with the real 3D scene.
import { INK, LOGO, YELLOW, logo, symbol } from '../lib/brand.mjs'

export const share = ({ display, text, scene }) => `<style>
@font-face{font-family:D;src:url(data:font/woff2;base64,${display})}
@font-face{font-family:T;src:url(data:font/woff2;base64,${text});font-weight:400 800}
.yellow{position:relative;width:1200px;height:630px;background:${YELLOW};color:${INK};overflow:hidden}
.scene{position:fixed;inset:0;z-index:1;width:1200px;height:630px}
.stage{position:absolute;right:96px;top:92px;width:396px;height:396px}
.flat .scene{display:none}
.stage svg{display:none}
.flat .stage svg{display:block}
h1{position:absolute;z-index:2;left:60px;top:62px;margin:0;font:700 94px/.93 D;letter-spacing:-.038em}
p{position:absolute;z-index:2;left:64px;bottom:56px;margin:0;font:600 30px/1.3 T}
</style><script type="module">${scene}</script><div class="yellow">
<canvas class="scene"></canvas>
<div class="stage" data-shape="logo" data-tone="yellow"><svg viewBox="0 0 84 84">${symbol(INK, INK)}</svg></div>
<h1>Your coding<br>agent shouldn’t<br>make the same<br>mistake twice.</h1>
<p><svg style="display:inline-block;vertical-align:-6px;margin-right:18px" width="188" height="34" viewBox="${LOGO.box}">${logo(INK, INK)}</svg> One fix, one rule, in your repository.</p>
</div>`
