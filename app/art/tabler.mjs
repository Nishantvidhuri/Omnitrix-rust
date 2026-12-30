// Tabler icons (MIT licence, tabler.io/icons) from react-icons, as one sheet for icons.py.
// Run: node app/art/tabler.mjs FOLDER_WITH_node_modules out.html, screenshot that page at 11776 x 512 (headless Chrome),
// then: studio/.venv/bin/python app/art/icons.py [preview.png] [that screenshot]
import { createRequire } from 'node:module'
import { writeFileSync } from 'node:fs'
const r = createRequire(process.argv[2] + '/package.json')
const tb = r('react-icons/tb'), { renderToStaticMarkup } = r('react-dom/server'), { createElement } = r('react')
// in the order of icons.py
const names = ['TbHourglass', 'TbClock', 'TbRotateClockwise', 'TbArrowsExchange', 'TbHandStop', 'TbMoon', 'TbDeviceMobileVibration', 'TbSettings', 'TbDroplet', 'TbPill', 'TbSun', 'TbX', 'TbHeartbeat', 'TbShoe', 'TbStopwatch', 'TbBulb', 'TbMusic', 'TbPower', 'TbBell', 'TbBolt', 'TbVolume', 'TbPhone', 'TbUser']
const missing = names.filter(n => !tb[n]); if (missing.length) console.log('missing', missing)
const z = 512
writeFileSync(process.argv[3], `<style>body{margin:0;background:#000;color:#fff}svg{display:block;width:${z}px;height:${z}px;float:left}</style><div style="width:${z * names.length}px">` + names.filter(n => tb[n]).map(n => renderToStaticMarkup(createElement(tb[n], { size: z, strokeWidth: 1.6, viewBox: '1 1 22 22' }))).join('') + '</div>')
console.log(names.length)
