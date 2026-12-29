// Draws the icon set: node icons.js <folder> (needs PW and EXE, like the tests). Every icon is 256x256.
const G = { sun: ['#ffc07a', '#ff7d6b', '#d9487f'], dusk: ['#b07bd0', '#7a4fa8', '#4a2d66'], night: ['#5a6bd8', '#3d3f9e', '#241f58'], rose: ['#ff9db0', '#e8608a', '#9c3a78'], mint: ['#8fe0c8', '#3fa899', '#1f6470'], teal: ['#8ad4ee', '#3f8fc8', '#234f86'], gold: ['#ffdc8a', '#ffb054', '#ee7a4a'] };
const defs = Object.entries(G).map(([k, c]) => `<linearGradient id="${k}" x1=".1" y1="0" x2=".9" y2="1">${c.map((x, i) => `<stop offset="${i / 2}" stop-color="${x}"/>`).join('')}</linearGradient>`).join('');
const tile = (g, art) => `<rect x="14" y="14" width="228" height="228" rx="54" fill="url(#${g})"/><g fill="none" stroke="#fff" stroke-width="15" stroke-linecap="round" stroke-linejoin="round">${art}</g>`;
const W = 'fill="#fff" stroke="none"';
const back = '<path d="M22 72a22 22 0 0 1 22-22h48c8 0 14 3 19 9l12 15h89a22 22 0 0 1 22 22v104H22z" fill="#a83c6b"/>';
const front = '<rect x="14" y="92" width="228" height="124" rx="24" fill="url(#sun)"/><path d="M38 93h180a24 24 0 0 1 24 24v3a24 24 0 0 0-24-24H38a24 24 0 0 0-24 24v-3a24 24 0 0 1 24-24z" fill="#fff" opacity=".45"/>';
const bird = '<path transform="translate(128 156) rotate(38) scale(.72) translate(-50 -50)" fill="#fff" opacity=".9" d="M50 17C53 20 54.6 26 55.2 32C75 27 92 42 98 72C87 53 71 46 56.2 51C55.6 61 56.4 71 59.5 86L50 76L40.5 86C43.6 71 44.4 61 43.8 51C29 46 13 53 2 72C8 42 25 27 44.8 32C45.4 26 47 20 50 17Z"/>';
const can = '<path d="M50 84h156l-13 128a26 26 0 0 1-26 23H89a26 26 0 0 1-26-23z" fill="url(#dusk)"/><path d="M101 118l6 78M155 118l-6 78" stroke="#fff" stroke-width="12" stroke-linecap="round" opacity=".75"/><rect x="34" y="62" width="188" height="28" rx="14" fill="#c79be0"/>';
const icons = {
  folder: back + front + bird,
  'folder-open': back + '<path d="M50 116h190a14 14 0 0 1 13 18l-22 68a20 20 0 0 1-19 14H26a12 12 0 0 1-12-15l22-74a14 14 0 0 1 14-11z" fill="url(#sun)"/>',
  bin: can,
  'bin-full': '<path d="M66 70l14-42 44 12 8-24 46 18-8 40z" fill="#ffe2c4"/><path d="M118 70l16-36 40 14-6 24z" fill="#ffb98a"/>' + can,
  computer: '<rect x="18" y="36" width="220" height="148" rx="24" fill="url(#night)"/><rect x="34" y="52" width="188" height="116" rx="12" fill="url(#sun)"/><path d="M34 140c40-26 70 8 104-10s60-14 84 0v26a12 12 0 0 1-12 12H46a12 12 0 0 1-12-12z" fill="#241f58"/><path d="M108 184h40l6 30h-52z" fill="#3d3f9e"/><rect x="74" y="208" width="108" height="18" rx="9" fill="#5a6bd8"/>',
  drive: '<rect x="18" y="72" width="220" height="112" rx="28" fill="url(#night)"/><rect x="42" y="104" width="116" height="16" rx="8" fill="#fff" opacity=".3"/><rect x="42" y="104" width="70" height="16" rx="8" fill="#ff9270"/><circle cx="202" cy="148" r="11" fill="#ffc07a"/>',
  internet: tile('night', '<circle cx="128" cy="128" r="70"/><path d="M58 128h140M128 58c-44 40-44 100 0 140M128 58c44 40 44 100 0 140"/>'),
  ask: tile('dusk', `<path ${W} d="M126 62c7 38 22 53 60 60-38 7-53 22-60 60-7-38-22-53-60-60 38-7 53-22 60-60z"/><path ${W} d="M184 56c3 15 9 21 24 24-15 3-21 9-24 24-3-15-9-21-24-24 15-3 21-9 24-24z"/>`),
  files: tile('sun', '<path d="M62 88a14 14 0 0 1 14-14h34l18 20h54a14 14 0 0 1 14 14v64a14 14 0 0 1-14 14H76a14 14 0 0 1-14-14z"/><path d="M62 122h134"/>'),
  catalog: tile('teal', '<rect x="66" y="66" width="50" height="50" rx="12"/><rect x="66" y="140" width="50" height="50" rx="12"/><rect x="140" y="140" width="50" height="50" rx="12"/><path d="M165 64v54M138 91h54"/>'),
  guide: tile('mint', `<path d="M128 86c-18-14-42-18-68-16v104c26-2 50 2 68 16 18-14 42-18 68-16V70c-26-2-50 2-68 16zM128 86v104"/>`),
  store: tile('rose', '<path d="M66 100h124l-8 80a14 14 0 0 1-14 12H88a14 14 0 0 1-14-12zM98 122V88a30 30 0 0 1 60 0v34"/>'),
  snip: tile('gold', `<path d="M64 98V78a14 14 0 0 1 14-14h20M158 64h20a14 14 0 0 1 14 14v20M192 158v20a14 14 0 0 1-14 14h-20M98 192H78a14 14 0 0 1-14-14v-20"/><circle ${W} cx="128" cy="128" r="24"/>`),
  photo: tile('rose', `<rect x="58" y="68" width="140" height="120" rx="20"/><circle ${W} cx="98" cy="106" r="13"/><path d="M62 172l40-36 28 24 26-30 38 38"/>`),
  pdf: tile('sun', '<path d="M82 56h60l38 38v92a14 14 0 0 1-14 14H82a14 14 0 0 1-14-14V70a14 14 0 0 1 14-14zM140 58v38h38M96 132h64M96 164h44"/>'),
  music: tile('night', `<path d="M102 178V80l84-18v98"/><circle ${W} cx="82" cy="178" r="22"/><circle ${W} cx="166" cy="160" r="22"/>`),
  load: tile('mint', '<path d="M50 136h34l20-52 34 92 22-62 10 22h36"/>'),
  settings: tile('dusk', `<path d="M62 92h132M62 164h132"/><circle cx="102" cy="92" r="19" fill="#7a4fa8"/><circle cx="156" cy="164" r="19" fill="#6a4398"/>`),
  notepad: tile('gold', '<path d="M78 66h100a12 12 0 0 1 12 12v106a12 12 0 0 1-12 12H78a12 12 0 0 1-12-12V78a12 12 0 0 1 12-12zM100 52v26M156 52v26M94 110h68M94 138h68M94 166h38"/>'),
  paint: tile('rose', `<path d="M128 56c-42 0-74 31-74 71s32 73 72 73c14 0 18-10 13-20-6-12 1-24 15-24h20c17 0 28-12 28-30 0-41-33-70-74-70z"/><circle ${W} cx="92" cy="122" r="11"/><circle ${W} cx="120" cy="92" r="11"/><circle ${W} cx="158" cy="102" r="11"/>`),
  camera: tile('mint', '<path d="M60 88h28l14-22h52l14 22h28a12 12 0 0 1 12 12v76a12 12 0 0 1-12 12H60a12 12 0 0 1-12-12v-76a12 12 0 0 1 12-12z"/><circle cx="128" cy="134" r="28"/>'),
  player: tile('dusk', `<circle cx="128" cy="128" r="72"/><path ${W} d="M110 94c0-6 6-9 11-6l46 33c5 3 5 11 0 14l-46 33c-5 3-11 0-11-6z"/>`),
  calculator: tile('mint', `<rect x="70" y="52" width="116" height="152" rx="18"/><path d="M96 86h64"/>${[128, 164].map(y => [100, 128, 156].map(x => `<circle ${W} cx="${x}" cy="${y}" r="9"/>`).join('')).join('')}`),
  security: tile('mint', '<path d="M128 52l62 22v48c0 40-26 66-62 82-36-16-62-42-62-82V74zM100 128l20 20 38-40"/>'),
  tools: tile('night', '<path d="M52 98a12 12 0 0 1 12-12h128a12 12 0 0 1 12 12v80a12 12 0 0 1-12 12H64a12 12 0 0 1-12-12zM98 86V72a10 10 0 0 1 10-10h40a10 10 0 0 1 10 10v14M52 132h152M128 120v24"/>'),
  keyboard: tile('dusk', `<rect x="44" y="78" width="168" height="100" rx="18"/>${[76, 102, 128, 154, 180].map(x => `<circle ${W} cx="${x}" cy="110" r="8"/>`).join('')}<path d="M92 146h72"/>`),
  magnifier: tile('dusk', '<circle cx="114" cy="114" r="54"/><path d="M154 154l44 44M114 92v44M92 114h44"/>'),
  narrator: tile('dusk', '<path d="M58 108v40h28l40 34V74l-40 34zM154 104c14 14 14 34 0 48M178 82c26 26 26 66 0 92"/>'),
  voice: tile('dusk', '<rect x="100" y="48" width="56" height="96" rx="28"/><path d="M70 122c0 34 24 56 58 56s58-22 58-56M128 178v30"/>'),
  captions: tile('dusk', '<rect x="46" y="68" width="164" height="120" rx="20"/><path d="M78 124h34M136 124h42M78 154h62M164 154h14"/>'),
};
const svg = a => `<svg xmlns="http://www.w3.org/2000/svg" width="256" height="256" viewBox="0 0 256 256"><defs>${defs}</defs>${a}</svg>`;
(async () => {
  const b = await require(process.env.PW).chromium.launch({ executablePath: process.env.EXE }), p = await b.newPage({ viewport: { width: 256, height: 256 } });
  for (const [n, a] of Object.entries(icons)) { await p.setContent('<style>body{margin:0}svg{display:block}</style>' + svg(a)); await p.screenshot({ path: `${process.argv[2]}/${n}.png`, omitBackground: true }); }
  await b.close();
})();
