// Every picture in the game, drawn here as SVG on a 64 by 64 square: the
// spaces of the park, the six characters, the pairs' symbols, the die and the
// coin. All of it is this app's own.
//
//   Art.space( "lemonade" )   an <svg> of a space's picture
//   Art.face( "snail" )       an <svg> of a character on its color
//   Art.use( "space-gate" , x , y , size )   the same inside another <svg>
//
// The colors are the game's own in every theme, like the pieces of a board.
const Art = {
	ns: "http://www.w3.org/2000/svg",

	// Each character's color, and the ink that reads on it.
	characters: {
		snail: { color: "#7a4fc0" , ink: "#ffffff" },
		toad: { color: "#3f7d2c" , ink: "#ffffff" },
		robin: { color: "#c8372d" , ink: "#ffffff" },
		beetle: { color: "#1f63b8" , ink: "#ffffff" },
		hedgehog: { color: "#9a5a16" , ink: "#ffffff" },
		newt: { color: "#0b7c80" , ink: "#ffffff" },
	},

	// The pairs of stalls: a color and a symbol, so neither has to do alone.
	groups: [
		{ color: "#f4c430" , ink: "#3b2c00" , symbol: "sun" },
		{ color: "#7cc36a" , ink: "#12310a" , symbol: "clover" },
		{ color: "#f29ac0" , ink: "#4a0f2b" , symbol: "heart" },
		{ color: "#f08a3c" , ink: "#3d1a00" , symbol: "leaf" },
		{ color: "#58b7dc" , ink: "#05303f" , symbol: "drop" },
		{ color: "#a98be0" , ink: "#23104d" , symbol: "moon" },
		{ color: "#e2574c" , ink: "#ffffff" , symbol: "star" },
		{ color: "#17695f" , ink: "#ffffff" , symbol: "flag" },
	],

	symbols: {
		sun: '<circle cx="32" cy="32" r="13"/><path d="M32 4v11M32 49v11M4 32h11M49 32h11M12 12l8 8M44 44l8 8M52 12l-8 8M20 44l-8 8" stroke="currentColor" stroke-width="6" stroke-linecap="round"/>',
		clover: '<circle cx="32" cy="18" r="13"/><circle cx="18" cy="36" r="13"/><circle cx="46" cy="36" r="13"/><path d="M29 34h6l4 26H25z"/>',
		heart: '<path d="M32 57C8 40 5 28 8 19 12 7 27 7 32 19 37 7 52 7 56 19c3 9 0 21-24 38z"/>',
		leaf: '<path d="M8 56C4 24 24 6 58 6 60 40 42 58 16 50l-6 9z"/>',
		drop: '<path d="M32 4c14 19 20 27 20 36a20 20 0 0 1-40 0C12 31 18 23 32 4z"/>',
		moon: '<path d="M42 6A27 27 0 1 0 58 44 23 23 0 0 1 42 6z"/>',
		star: '<path d="M32 4l8.5 18.5L60 25 45.5 39 49.5 59 32 49 14.5 59 18.5 39 4 25l19.5-2.500z"/>',
		flag: '<path d="M10 4h7v56h-7zM17 8h38L43 21l12 13H17z"/>',
	},

	spaces: {
		gate: '<path d="M6 58V26h10v32zM48 58V26h10v32z" fill="#b5703c"/><path d="M3 26L11 12l8 14zM45 26l8-14 8 14z" fill="#d8453b"/><path d="M14 30Q32 8 50 30l-4 5Q32 18 18 35z" fill="#f4c430"/><path d="M20 58V38M28 58V32M36 58V32M44 58V38" stroke="#7d4a22" stroke-width="3.5" stroke-linecap="round"/><path d="M16 46h32" stroke="#7d4a22" stroke-width="3"/><path d="M11 12V4l7 3-7 3M53 12V4l7 3-7 3" fill="#3f9d6b" stroke="#3f9d6b"/>',
		lemonade: '<path d="M12 30v20M52 30v20" stroke="#8a5a2b" stroke-width="4"/><path d="M8 40h48v12H8z" fill="#c98544"/><path d="M8 40h48v4H8z" fill="#e0a566"/><path d="M6 26Q32 0 58 26z" fill="#f4c430"/><path d="M19 26Q22 13 32 13 42 13 45 26z" fill="#fff6d8"/><path d="M27 28h11l-2 12h-7z" fill="#ffe45e" stroke="#d9a400" stroke-width="1.5"/><path d="M34 28l5-7" stroke="#d8453b" stroke-width="2.5" stroke-linecap="round"/><circle cx="18" cy="56" r="6" fill="#5b3a1d"/><circle cx="46" cy="56" r="6" fill="#5b3a1d"/><circle cx="18" cy="56" r="2" fill="#e0a566"/><circle cx="46" cy="56" r="2" fill="#e0a566"/>',
		pinwheel: '<path d="M32 28v34" stroke="#8a5a2b" stroke-width="4" stroke-linecap="round"/><path d="M32 26V4q16 4 0 22z" fill="#e2574c"/><path d="M32 26h22q-4 16-22 0z" fill="#58b7dc"/><path d="M32 26v22q-16-4 0-22z" fill="#7cc36a"/><path d="M32 26H10q4-16 22 0z" fill="#f4c430"/><circle cx="32" cy="26" r="4" fill="#fff"/><path d="M20 62q12-9 24 0z" fill="#5fa84c"/>',
		frog: '<ellipse cx="32" cy="56" rx="26" ry="6" fill="#3d8f5a"/><path d="M12 50q-6-14 8-14M52 50q6-14-8-14" fill="none" stroke="#4c9a35" stroke-width="7" stroke-linecap="round"/><ellipse cx="32" cy="40" rx="18" ry="14" fill="#6cc04a"/><circle cx="22" cy="24" r="8" fill="#6cc04a"/><circle cx="42" cy="24" r="8" fill="#6cc04a"/><circle cx="22" cy="23" r="4.5" fill="#fff"/><circle cx="42" cy="23" r="4.5" fill="#fff"/><circle cx="23" cy="23" r="2.2" fill="#1c2b14"/><circle cx="41" cy="23" r="2.2" fill="#1c2b14"/><path d="M22 40q10 8 20 0" fill="none" stroke="#2c5a1a" stroke-width="2.5" stroke-linecap="round"/><circle cx="19" cy="38" r="2.5" fill="#f29ac0"/><circle cx="45" cy="38" r="2.5" fill="#f29ac0"/>',
		bubble: '<path d="M10 58V32L32 16l22 16v26z" fill="#d8453b"/><path d="M6 34L32 14l26 20" fill="none" stroke="#fff" stroke-width="4" stroke-linecap="round" stroke-linejoin="round"/><path d="M24 58V42h16v16z" fill="#fff6e6"/><path d="M24 42l16 16M40 42L24 58" stroke="#d8453b" stroke-width="2"/><circle cx="14" cy="14" r="8" fill="#bfe8f7" stroke="#58b7dc" stroke-width="1.5"/><circle cx="50" cy="12" r="6" fill="#dff4fb" stroke="#58b7dc" stroke-width="1.5"/><circle cx="33" cy="6" r="4" fill="#bfe8f7" stroke="#58b7dc" stroke-width="1.5"/><path d="M10 12q2-3 5-3M47 10q1-2 3-2" stroke="#fff" stroke-width="2" fill="none" stroke-linecap="round"/>',
		mirror: '<path d="M14 60V22a18 18 0 0 1 36 0v38z" fill="#c2547f"/><path d="M20 56V23a12 12 0 0 1 24 0v33z" fill="#cdeefb"/><path d="M24 50V24a8 8 0 0 1 16 0v26z" fill="#a9dcf0"/><path d="M28 44V26a4 4 0 0 1 8 0v18z" fill="#7cc4e0"/><path d="M23 22l8-8M23 30l14-14" stroke="#fff" stroke-width="2.5" stroke-linecap="round"/><path d="M8 60h48" stroke="#7c2e4e" stroke-width="5" stroke-linecap="round"/><circle cx="32" cy="5" r="3" fill="#f4c430"/>',
		snail: '<path d="M4 58h56" stroke="#5fa84c" stroke-width="4" stroke-linecap="round"/><path d="M8 54q-2-6 6-6h34q0-14 4-18 7-4 7 5 0 19-11 19z" fill="#f3c38b"/><circle cx="27" cy="36" r="17" fill="#c56fa0"/><path d="M27 36q0-5 5-4 6 2 4 8-4 8-13 4-7-6-3-14 6-9 17-4" fill="none" stroke="#fff" stroke-width="3" stroke-linecap="round"/><path d="M53 31l-3-10M57 31l3-9" stroke="#f3c38b" stroke-width="2.5" stroke-linecap="round"/><circle cx="50" cy="20" r="2.5" fill="#33231a"/><circle cx="60" cy="21" r="2.5" fill="#33231a"/><path d="M50 40q4 3 7 0" stroke="#7a4a20" stroke-width="2" fill="none" stroke-linecap="round"/><path d="M6 20h12M4 28h7" stroke="#b8b8c8" stroke-width="2.5" stroke-linecap="round"/>',
		treehouse: '<path d="M27 62V34h10v28z" fill="#8a5a2b"/><circle cx="18" cy="26" r="15" fill="#4f9d45"/><circle cx="46" cy="26" r="15" fill="#4f9d45"/><circle cx="32" cy="15" r="14" fill="#65b558"/><path d="M18 26h28v18H18z" fill="#d99a55"/><path d="M14 28l18-14 18 14z" fill="#b8432f"/><path d="M28 44V33h8v11z" fill="#5b3a1d"/><path d="M42 44v18M50 44v18M42 49h8M42 55h8" stroke="#7d4a22" stroke-width="2.5" stroke-linecap="round"/>',
		trampoline: '<path d="M12 46L8 60M52 46l4 14M24 50v10M40 50v10" stroke="#5a6470" stroke-width="3.5" stroke-linecap="round"/><ellipse cx="32" cy="45" rx="27" ry="8" fill="#f08a3c"/><ellipse cx="32" cy="44" rx="20" ry="5" fill="#2c3440"/><circle cx="32" cy="12" r="6" fill="#ffd9b3"/><path d="M32 18v10M32 21L20 13M32 21l12-8M32 28l-9 5M32 28l9 5" stroke="#1f63b8" stroke-width="4" stroke-linecap="round" fill="none"/><path d="M26 9q6-7 12 0" fill="#7d4a22"/><path d="M12 32v-9M9 26l3-3 3 3M52 32v-9M49 26l3-3 3 3" stroke="#7cc36a" stroke-width="2.5" fill="none" stroke-linecap="round" stroke-linejoin="round"/>',
		canoe: '<path d="M4 58V28Q8 4 32 4t28 24v30z" fill="#6d7486"/><path d="M12 58V32q4-18 20-18t20 18v26z" fill="#2f3547"/><path d="M12 48q5-4 10 0t10 0 10 0 10 0v10H12z" fill="#58b7dc"/><path d="M14 40h36q-4 11-10 11H24q-6 0-10-11z" fill="#d8743a"/><path d="M24 40v-7M24 26a4 4 0 1 0 .1 0" fill="#ffd9b3" stroke="#f4c430" stroke-width="3"/><path d="M42 24L30 50" stroke="#e0b070" stroke-width="3" stroke-linecap="round"/><path d="M20 14l3 7 3-8M38 13l3 8 3-6" fill="#6d7486"/>',
		echo: '<path d="M4 58V34Q8 10 32 10t28 24v24z" fill="#5b8f63"/><path d="M14 58V38q3-17 18-17t18 17v20z" fill="#26364a"/><path d="M4 58h56" stroke="#8a6b44" stroke-width="5" stroke-linecap="round"/><circle cx="32" cy="46" r="5" fill="#f4c430"/><path d="M24 40q-4 6 0 12M40 40q4 6 0 12M19 36q-6 10 0 20M45 36q6 10 0 20" stroke="#bfe8f7" stroke-width="2.5" fill="none" stroke-linecap="round"/><path d="M12 22q4-6 9-8M48 16q3 2 5 5" stroke="#9fd0a0" stroke-width="3" stroke-linecap="round" fill="none"/>',
		swings: '<path d="M32 8v52" stroke="#7a5fb8" stroke-width="5" stroke-linecap="round"/><path d="M6 20Q32-6 58 20z" fill="#a98be0"/><path d="M20 20Q24 6 32 6t12 14z" fill="#f3ecff"/><path d="M12 20L6 42M52 20l6 22M22 20l-3 20M42 20l3 20" stroke="#8d8aa0" stroke-width="2"/><path d="M1 42h10v5H1zM53 42h10v5H53zM14 40h10v5H14zM40 40h10v5H40z" fill="#f4c430"/><path d="M18 60q0-7 7-7 3-5 8-3 6-3 8 3 6 0 6 7z" fill="#e6f1f8"/>',
		rocket: '<path d="M32 2q15 14 12 36H20Q17 16 32 2z" fill="#f1f3f8"/><path d="M32 2q8 7 11 16H21q3-9 11-16z" fill="#7a4fc0"/><circle cx="32" cy="26" r="6" fill="#58b7dc" stroke="#23104d" stroke-width="2"/><path d="M20 30L9 44l11-3zM44 30l11 14-11-3z" fill="#7a4fc0"/><path d="M24 40h16l-3 6H27z" fill="#5a6470"/><path d="M27 47h10q0 9-5 15-5-6-5-15z" fill="#f08a3c"/><path d="M30 47h4q0 5-2 9-2-4-2-9z" fill="#ffe45e"/><path d="M8 12l1.5 3.500L13 17l-3.5 1.500L8 22l-1.5-3.500L3 17l3.5-1.500zM55 8l1 2.5 2.5 1-2.5 1-1 2.5-1-2.5-2.5-1 2.5-1z" fill="#f4c430"/>',
		comet: '<path d="M4 56Q16 18 34 34T60 12" fill="none" stroke="#5a6470" stroke-width="4"/><path d="M4 60V56M14 60V40M24 60V32M34 60V36M44 60V38M54 60V24" stroke="#8d94a3" stroke-width="2.5"/><path d="M22 20l18-2 5 11-20 4z" fill="#e2574c"/><path d="M38 16l5 14" stroke="#fff" stroke-width="2.5"/><circle cx="28" cy="15" r="4.5" fill="#ffd9b3"/><circle cx="37" cy="13" r="4.5" fill="#ffd9b3"/><path d="M26 12l-5-6M35 9l-4-6" stroke="#7d4a22" stroke-width="2.5" stroke-linecap="round"/><path d="M19 22L4 18l14 9L6 30l17 3z" fill="#f4c430"/>',
		volcano: '<path d="M2 60l18-36h24l18 36z" fill="#8a5a4a"/><path d="M20 24h24l4 9-6 3-4 8-5-7-5 9-5-10-7-3z" fill="#e2574c"/><path d="M26 24q-3-10 4-16 0 6 5 8 6-4 4-10 8 9 1 18z" fill="#f08a3c"/><path d="M30 24q0-6 4-7 4 3 2 7z" fill="#ffe45e"/><circle cx="16" cy="12" r="3" fill="#e2574c"/><circle cx="49" cy="10" r="3.5" fill="#e2574c"/><path d="M24 60V49h16v11z" fill="#2c1d18"/><path d="M27 57h10l-2-5h-6z" fill="#58b7dc"/>',
		lantern: '<path d="M4 10Q32 24 60 10" fill="none" stroke="#6d5a8a" stroke-width="2.5"/><path d="M14 14v6M32 17v8M50 14v6" stroke="#6d5a8a" stroke-width="2"/><rect x="6" y="20" width="16" height="20" rx="7" fill="#e2574c"/><rect x="24" y="25" width="16" height="22" rx="7" fill="#f4c430"/><rect x="42" y="20" width="16" height="20" rx="7" fill="#58b7dc"/><path d="M14 22v16M32 27v18M50 22v16" stroke="#fff" stroke-width="2.5" opacity=".7"/><path d="M14 40v8M32 47v8M50 40v8" stroke="#d99a55" stroke-width="3" stroke-linecap="round"/><path d="M6 60h52" stroke="#6d5a8a" stroke-width="3" stroke-linecap="round" stroke-dasharray="1 7"/>',
		robots: '<path d="M10 24h22v18H10z" fill="#8fb3c9"/><path d="M14 8h14v13H14z" fill="#b9d3e2"/><circle cx="18" cy="14" r="2.2" fill="#223"/><circle cx="25" cy="14" r="2.2" fill="#223"/><path d="M21 8V3" stroke="#5a6470" stroke-width="2.5"/><circle cx="21" cy="3" r="2.5" fill="#e2574c"/><path d="M14 42v12M27 42v12" stroke="#5a6470" stroke-width="4"/><path d="M32 30l8 6M10 30l-6 9" stroke="#5a6470" stroke-width="3.5" stroke-linecap="round"/><ellipse cx="48" cy="40" rx="13" ry="4" fill="#fff6e6"/><path d="M35 40v13q13 8 26 0V40q-13 8-26 0z" fill="#d8453b"/><path d="M42 44v13M54 44v13" stroke="#f4c430" stroke-width="2.5"/><path d="M50 26V12l9-2v14" fill="none" stroke="#7a4fc0" stroke-width="3"/><circle cx="47" cy="26" r="3.5" fill="#7a4fc0"/><circle cx="56" cy="24" r="3.5" fill="#7a4fc0"/>',
		tram: '<path d="M2 54h60" stroke="#6d7486" stroke-width="4"/><path d="M8 22h48q4 0 4 5v19H4V27q0-5 4-5z" fill="currentColor"/><path d="M4 16q28-10 56 0l-3 6H7z" fill="#fff6e6"/><path d="M10 27h12v11H10zM26 27h12v11H26zM42 27h12v11H42z" fill="#d5f0fb"/><path d="M4 42h56v4H4z" fill="#fff" opacity=".55"/><circle cx="17" cy="50" r="6" fill="#2c3440"/><circle cx="47" cy="50" r="6" fill="#2c3440"/><circle cx="17" cy="50" r="2" fill="#c8ccd6"/><circle cx="47" cy="50" r="2" fill="#c8ccd6"/>',
		well: '<path d="M14 24v24M50 24v24" stroke="#8a5a2b" stroke-width="4.5"/><path d="M4 26L32 4l28 22z" fill="#c8553d"/><path d="M32 22v10" stroke="#8d8aa0" stroke-width="2"/><path d="M27 32h10l-2 8h-6z" fill="#b5703c"/><ellipse cx="32" cy="44" rx="22" ry="6" fill="#58b7dc"/><path d="M10 44v14q22 8 44 0V44q-22 10-44 0z" fill="#a4abb8"/><path d="M10 52q22 9 44 0M24 50v11M40 50v11" stroke="#7b8291" stroke-width="2" fill="none"/><circle cx="26" cy="43" r="3" fill="#f4c430"/><circle cx="38" cy="44" r="3" fill="#f4c430"/>',
		meadow: '<circle cx="46" cy="18" r="10" fill="#f4c430"/><path d="M0 46q16-14 32-6t32-4v26H0z" fill="#7cc36a"/><path d="M12 44L46 34" stroke="#d99a55" stroke-width="0"/><path d="M8 16v32M56 24v24" stroke="#8a5a2b" stroke-width="4" stroke-linecap="round"/><path d="M8 26q24 30 48 6-6 24-28 20Q14 48 8 26z" fill="#e2574c"/><path d="M14 34q20 18 38 2" stroke="#fff" stroke-width="3" fill="none"/><path d="M22 10h7l-7 8h7M34 4h5l-5 6h5" stroke="#5b6fb0" stroke-width="2.5" fill="none" stroke-linecap="round" stroke-linejoin="round"/>',
		puddle: '<ellipse cx="32" cy="50" rx="29" ry="11" fill="#8a6b44"/><ellipse cx="32" cy="49" rx="22" ry="7" fill="#a9875a"/><path d="M22 14h13v18q12 2 12 10 0 5-6 5H22z" fill="#f4c430"/><path d="M22 14h13v5H22z" fill="#d9a400"/><path d="M22 43h25q0 5-6 5H22z" fill="#8a5a00"/><path d="M8 38l-4-7M54 34l5-7M14 32l-2-9" stroke="#8a6b44" stroke-width="4" stroke-linecap="round"/>',
		surprise: '<path d="M8 28h48v32H8z" fill="#ef7fb0"/><path d="M4 20h56v11H4z" fill="#f29ac0"/><path d="M27 20h10v40H27z" fill="#fff"/><path d="M32 20Q12 18 16 8q8-6 16 12zM32 20q20-2 16-12-8-6-16 12z" fill="#7a4fc0"/><path d="M50 38l1.5 4L56 43.5 51.5 45 50 49l-1.5-4L44 43.500l4.5-1.500zM16 42l1 3 3 1-3 1-1 3-1-3-3-1 3-1z" fill="#ffe45e"/>',
		toffee: '<path d="M18 40v20M46 40v20" stroke="#c98f5a" stroke-width="4" stroke-linecap="round"/><circle cx="18" cy="28" r="14" fill="#c8372d"/><circle cx="46" cy="28" r="14" fill="#8f2440"/><path d="M8 22q10-12 20 0" fill="none" stroke="#ff9a8a" stroke-width="3" stroke-linecap="round"/><path d="M36 22q10-12 20 0" fill="none" stroke="#e06a8a" stroke-width="3" stroke-linecap="round"/><path d="M10 40h16M38 40h16" stroke="#f0b04a" stroke-width="4" stroke-linecap="round"/>',
		kites: '<path d="M40 4l16 18-22 20-10-22z" fill="#e2574c"/><path d="M40 4l-6 38M24 20l32 2" stroke="#fff" stroke-width="2"/><path d="M34 42q-14 2-10 10t-14 8" fill="none" stroke="#5a6470" stroke-width="2.5"/><path d="M26 46l-7-3 2 7zM20 57l-3-6-4 5z" fill="#f4c430"/><path d="M12 8l9 9-9 12-8-12z" fill="#58b7dc"/>',
		hoops: '<path d="M14 58V30M32 58V22M50 58V30" stroke="#b5703c" stroke-width="6" stroke-linecap="round"/><path d="M4 60h56" stroke="#7d4a22" stroke-width="5" stroke-linecap="round"/><ellipse cx="14" cy="46" rx="10" ry="4" fill="none" stroke="#e2574c" stroke-width="4"/><ellipse cx="50" cy="50" rx="10" ry="4" fill="none" stroke="#0b7c80" stroke-width="4"/><ellipse cx="33" cy="11" rx="12" ry="5" fill="none" stroke="#f4c430" stroke-width="4" transform="rotate(-14 33 11)"/>',
		ducks: '<path d="M2 48q7-6 15 0t15 0 15 0 15 0v12H2z" fill="#58b7dc"/><path d="M10 34q4 4 14 2 4-2 4-8a9 9 0 1 1 16 4q14-2 12 6-3 12-22 12T10 34z" fill="#f4c430"/><circle cx="37" cy="21" r="2.5" fill="#2c2a24"/><path d="M27 24l-10 2 10 4z" fill="#f08a3c"/><path d="M36 38q8 4 14-1" fill="none" stroke="#c98a00" stroke-width="2.5" stroke-linecap="round"/><path d="M4 55q7-5 14 0M34 55q7-5 14 0" fill="none" stroke="#d5f0fb" stroke-width="2.5"/>',
		teacups: '<ellipse cx="32" cy="56" rx="28" ry="5" fill="#a98be0"/><path d="M12 24h36v10q0 18-18 18T12 34z" fill="#f29ac0"/><path d="M48 28q12-2 10 8t-13 7" fill="none" stroke="#f29ac0" stroke-width="5"/><ellipse cx="30" cy="24" rx="18" ry="5" fill="#8a5a2b"/><path d="M14 36q16 7 32 0" fill="none" stroke="#fff" stroke-width="3"/><path d="M22 16q-4-5 1-10M34 16q-4-5 1-10" fill="none" stroke="#8d8aa0" stroke-width="3" stroke-linecap="round"/>',
		haymaze: '<path d="M4 14h56v46H4z" fill="#e0b04a"/><path d="M12 60V22h40v30H20V30h24v14H28" fill="none" stroke="#8a5a16" stroke-width="5" stroke-linejoin="round"/><path d="M6 14l4-7M18 14l2-8M30 14V5M42 14l-1-8M54 14l4-7" stroke="#c98f2a" stroke-width="3" stroke-linecap="round"/>',
		helter: '<path d="M22 18h20l6 42H16z" fill="#fff4e0"/><path d="M20 26l24 7v7L19 33zM18 41l28 8 1 7-30-9z" fill="#e2574c"/><path d="M18 18L32 3l14 15z" fill="#0b7c80"/><path d="M44 27q16 5 4 12T12 48q-10 6 6 11" fill="none" stroke="#f08a3c" stroke-width="5" stroke-linecap="round"/>',
		marbles: '<path d="M6 14l44 8M58 30L14 40M6 48l44 8" stroke="#b5703c" stroke-width="5" stroke-linecap="round"/><path d="M8 14v46M56 24v36" stroke="#7d4a22" stroke-width="4" stroke-linecap="round"/><circle cx="24" cy="10" r="6" fill="#7a4fc0"/><circle cx="38" cy="28" r="6" fill="#e2574c"/><circle cx="26" cy="45" r="6" fill="#3f8a3d"/><path d="M22 8l2-1M36 26l2-1M24 43l2-1" stroke="#fff" stroke-width="2" stroke-linecap="round"/>',
		owls: '<path d="M16 60V26h32v34z" fill="#8d8aa0"/><path d="M12 28L32 6l20 22z" fill="#5a349c"/><path d="M22 60V46a10 10 0 0 1 20 0v14z" fill="#4a4560"/><ellipse cx="32" cy="36" rx="10" ry="11" fill="#9a5a16"/><circle cx="28" cy="33" r="4" fill="#fff"/><circle cx="36" cy="33" r="4" fill="#fff"/><circle cx="28" cy="33" r="1.8" fill="#222"/><circle cx="36" cy="33" r="1.8" fill="#222"/><path d="M30 38h4l-2 4z" fill="#f4c430"/><path d="M23 28l4 1M41 28l-4 1" stroke="#5c3309" stroke-width="3" stroke-linecap="round"/>',
		crystal: '<path d="M2 60V34Q8 6 32 6t30 28v26z" fill="#4b5270"/><path d="M10 60V38q4-22 22-22t22 22v22z" fill="#1f2440"/><path d="M18 60l-4-16 6-8 6 8-2 16z" fill="#8fe3d0"/><path d="M30 60l-4-24 7-10 7 10-3 24z" fill="#a98be0"/><path d="M42 60l-2-13 6-8 5 8-1 13z" fill="#f29ac0"/><path d="M33 28v30M20 38v20M46 42v16" stroke="#fff" stroke-width="1.5" opacity=".7"/>',
		airship: '<ellipse cx="32" cy="24" rx="28" ry="16" fill="#e2574c"/><path d="M12 13q20 10 40 0M12 35q20-10 40 0" fill="none" stroke="#ffd9a0" stroke-width="3.5"/><path d="M4 24l-2-12 12 5zM4 24L2 36l12-5z" fill="#8f2440"/><path d="M22 39l2 9M42 39l-2 9" stroke="#5a6470" stroke-width="2.5"/><path d="M18 47h28l-4 11H22z" fill="#b5703c"/><circle cx="26" cy="52" r="2" fill="#d5f0fb"/><circle cx="32" cy="52" r="2" fill="#d5f0fb"/><circle cx="38" cy="52" r="2" fill="#d5f0fb"/>',
		dragons: '<path d="M2 52q7-5 15 0t15 0 15 0 15 0v9H2z" fill="#58b7dc"/><path d="M8 38h44q-3 13-12 13H20Q10 51 8 38z" fill="#3f8a3d"/><path d="M44 40V20q0-12 12-10l4 6-8 3v21z" fill="#4fa257"/><circle cx="53" cy="14" r="1.8" fill="#222"/><path d="M44 14l-6-5M43 21l-7-2M43 28l-7 1" stroke="#f4c430" stroke-width="3.5" stroke-linecap="round"/><path d="M10 38Q2 34 6 24" fill="none" stroke="#4fa257" stroke-width="5" stroke-linecap="round"/><circle cx="20" cy="32" r="5" fill="#f3c38b"/><circle cx="32" cy="32" r="5" fill="#c98f5a"/>',
		bouncer: '<path d="M6 58q-4-20 4-22h44q8 2 4 22z" fill="#7a4fc0"/><path d="M8 48h48" stroke="#a98be0" stroke-width="5"/><path d="M12 38V24M52 38V24" stroke="#5a349c" stroke-width="7" stroke-linecap="round"/><path d="M36 4a14 14 0 1 0 8 21A12 12 0 0 1 36 4z" fill="#ffd34d"/><path d="M22 33l-3 3M32 34v4M42 32l3 3" stroke="#5a6470" stroke-width="2.5" stroke-linecap="round"/>',
		starswing: '<path d="M14 60L32 8l18 52" fill="none" stroke="#5a6470" stroke-width="5" stroke-linecap="round" stroke-linejoin="round"/><path d="M32 10L16 38M32 10l-4 34" stroke="#8d8aa0" stroke-width="2.5"/><path d="M12 36l18 8-3 6-18-8z" fill="#e2574c"/><path d="M32 1l3 6 7 1-5 5 1 7-6-4-6 4 1-7-5-5 7-1z" fill="#ffd34d"/><circle cx="21" cy="33" r="4.5" fill="#f3c38b"/>',
		thunder: '<path d="M2 58Q12 12 26 34t18 4 18-22" fill="none" stroke="#5a349c" stroke-width="5"/><path d="M12 60V34M24 60V34M36 60V46M48 60V38M58 60V26" stroke="#a98be0" stroke-width="3"/><path d="M16 20l16-3 4 9-17 5z" fill="#e2574c"/><path d="M50 2L38 18h8l-5 14 15-19h-8z" fill="#ffd34d"/><circle cx="22" cy="16" r="4" fill="#f3c38b"/>',
		lighthouse: '<path d="M24 18h16l6 38H18z" fill="#fff4e8"/><path d="M23 26h18l1 8H22zM20 42h24l1 8H19z" fill="#0b7c80"/><path d="M24 8h16v10H24z" fill="#ffd34d"/><path d="M21 9L32 1l11 8z" fill="#c8372d"/><path d="M42 10l18-6v14zM22 10L4 4v14z" fill="#ffe89a"/><path d="M4 60q14-9 28-5t28 5z" fill="#6d7486"/><path d="M46 28h12v7H46z" fill="#e2574c"/><path d="M52 40v9M48 45l4 5 4-5" fill="none" stroke="#5a6470" stroke-width="2.5"/>',
		fireflies: '<path d="M0 0h64v64H0z" fill="none"/><path d="M12 24h40v32q0 5-5 5H17q-5 0-5-5z" fill="#2f4a5f"/><path d="M16 14h32v8H16z" fill="#8a5a2b"/><path d="M22 14q0-10 10-10t10 10" fill="none" stroke="#8a5a2b" stroke-width="3"/><circle cx="24" cy="34" r="7" fill="#ffe45e" opacity=".35"/><circle cx="24" cy="34" r="3.5" fill="#ffe45e"/><circle cx="40" cy="42" r="7" fill="#ffe45e" opacity=".35"/><circle cx="40" cy="42" r="3.5" fill="#ffe45e"/><circle cx="25" cy="52" r="3" fill="#c8f08a"/><path d="M18 57V29" stroke="#fff" stroke-width="2" opacity=".5"/>',
		brass: '<path d="M6 26h26L56 8v40L32 34H6z" fill="#e0a21a"/><ellipse cx="56" cy="28" rx="5" ry="20" fill="#ffd34d"/><path d="M16 34v12q0 6 6 6h8q6 0 6-6V36" fill="none" stroke="#c98a00" stroke-width="5"/><path d="M16 26v-8M24 26v-8M32 26v-8" stroke="#8a5a00" stroke-width="4" stroke-linecap="round"/><path d="M4 23v14" stroke="#8a5a00" stroke-width="4" stroke-linecap="round"/>',
		balloon: '<path d="M18 26q4 18 14 24M32 22v28M46 28q-4 14-14 22" fill="none" stroke="#5a6470" stroke-width="2"/><ellipse cx="17" cy="17" rx="10" ry="12" fill="#e2574c"/><ellipse cx="47" cy="19" rx="10" ry="12" fill="#58b7dc"/><ellipse cx="32" cy="14" rx="10" ry="12" fill="#f4c430"/><path d="M13 12q1-4 5-4M28 9q1-4 5-4M43 14q1-4 5-4" fill="none" stroke="#fff" stroke-width="2.5" stroke-linecap="round"/><path d="M14 46h36l-4 15H18z" fill="#7a4fc0"/><path d="M12 43h40v6H12z" fill="#a98be0"/>',
		puppets: '<path d="M6 12h52v48H6z" fill="#7a4fc0"/><path d="M14 20h36v24H14z" fill="#23104d"/><path d="M4 6h56v10q-4 6-9.3 0-4.7 6-9.3 0-4.7 6-9.4 0-4.6 6-9.3 0-4.7 6-9.3 0Q8 22 4 16z" fill="#f4c430"/><path d="M14 20h7q0 14-7 20zM50 20h-7q0 14 7 20z" fill="#e2574c"/><path d="M19 44q0-10 6-10t6 10zM33 44q0-10 6-10t6 10z" fill="#58b7dc"/><circle cx="25" cy="30" r="5.5" fill="#f3c38b"/><circle cx="39" cy="30" r="5.5" fill="#c98f5a"/><path d="M19 28l6-8 6 8z" fill="#7cc36a"/><path d="M33 28q6-10 12 0z" fill="#8f2440"/><path d="M6 44h52v5H6z" fill="#a98be0"/><path d="M16 49v11M32 49v11M48 49v11" stroke="#a98be0" stroke-width="5"/>',
		carousel: '<path d="M4 24Q14 18 32 4q18 14 28 20z" fill="#e2574c"/><path d="M22 24L32 4l10 20z" fill="#fff4e0"/><path d="M4 23h56v6H4z" fill="#f4c430"/><path d="M14 29v24M50 29v24" stroke="#c98a00" stroke-width="3"/><path d="M32 29v24" stroke="#c98a00" stroke-width="3"/><path d="M18 40q3-2 7 0h12l5-9 4 1 5 7-3 3-5-2-2 7v8h-4l-1-7H27l-3 7h-4l1-9q-4 0-5 5-3-7 2-11z" fill="#fff"/><path d="M42 31l-6 9 4 1 5-8z" fill="#f29ac0"/><path d="M27 40h8v5h-8z" fill="#7a4fc0"/><circle cx="46" cy="36" r="1.3" fill="#222"/><path d="M6 54h52v7H6z" fill="#a98be0"/>',
		paddleboat: '<path d="M2 50q7-5 15 0t15 0 15 0 15 0v11H2z" fill="#58b7dc"/><path d="M8 38h42l6 4q-2 10-10 10H16Q8 50 8 38z" fill="#f29ac0"/><path d="M18 20v18M42 20v18" stroke="#5a6470" stroke-width="3"/><path d="M10 20Q30 4 50 20z" fill="#e2574c"/><path d="M22 20q8-13 16 0z" fill="#fff4e0"/><circle cx="25" cy="29" r="4.5" fill="#f3c38b"/><circle cx="35" cy="29" r="4.5" fill="#c98f5a"/><path d="M20 38q0-5 5-5t5 5zM30 38q0-5 5-5t5 5z" fill="#7a4fc0"/><circle cx="14" cy="45" r="9" fill="#f4c430"/><path d="M14 36v18M5 45h18M8 39l12 12M20 39L8 51" stroke="#b5703c" stroke-width="2"/><path d="M2 56q7-4 15 0t15 0 15 0 15 0" fill="none" stroke="#d5f0fb" stroke-width="2.5"/>',
		waterslide: '<path d="M10 16v44M22 16v44" stroke="#8a5a2b" stroke-width="4"/><path d="M10 28h12M10 38h12M10 48h12" stroke="#c98f5a" stroke-width="3"/><path d="M6 14h22v5H6z" fill="#b5703c"/><path d="M20 15q18 2 14 14t10 15 16 8" fill="none" stroke="#f08a3c" stroke-width="14" stroke-linecap="round"/><path d="M20 15q18 2 14 14t10 15 16 8" fill="none" stroke="#8fd4ef" stroke-width="8" stroke-linecap="round"/><ellipse cx="37" cy="33" rx="8" ry="5" transform="rotate(35 37 33)" fill="#f4c430"/><circle cx="38" cy="26" r="5" fill="#f3c38b"/><path d="M33 30l-6-6M43 29l7-4" stroke="#f3c38b" stroke-width="3" stroke-linecap="round"/><path d="M26 56q6-5 12 0t12 0 12 0v6H26z" fill="#58b7dc"/>',
		golf: '<ellipse cx="32" cy="54" rx="30" ry="8" fill="#5fa84c"/><path d="M10 54l4-28h18l4 28z" fill="#fff4e0"/><path d="M11 27L23 13l12 14z" fill="#e2574c"/><path d="M18 54V44a5 5 0 0 1 10 0v10z" fill="#4a4560"/><g transform="translate(23 24)"><path d="M0 0L-15-13M0 0L13-15M0 0l15 13M0 0l-13 15" stroke="#f08a3c" stroke-width="5" stroke-linecap="round"/><circle r="3.5" fill="#8a5a2b"/></g><path d="M50 54V22" stroke="#5a6470" stroke-width="2.5"/><path d="M50 21l12 6-12 6z" fill="#e2574c"/><ellipse cx="50" cy="54" rx="5" ry="2" fill="#26364a"/><circle cx="39" cy="56" r="3.5" fill="#fff"/>',
		arcade: '<path d="M14 6h34l3 14-5 12 6 8v20H12z" fill="#7a4fc0"/><path d="M14 6h34l2 9H14z" fill="#f4c430"/><path d="M18 18h27l-4 14H18z" fill="#23104d"/><path d="M22 22h4v4h-4zM30 22h4v4h-4zM26 26h4v3h-4z" fill="#7cc36a"/><path d="M36 27h3v3h-3z" fill="#e2574c"/><path d="M14 34h32l6 7H14z" fill="#a98be0"/><path d="M23 38v-6" stroke="#5a6470" stroke-width="2.5"/><circle cx="23" cy="31" r="3" fill="#e2574c"/><circle cx="33" cy="37.5" r="2" fill="#f4c430"/><circle cx="40" cy="37.5" r="2" fill="#58b7dc"/><path d="M24 46h16v9H24z" fill="#23104d"/><path d="M30 48h4v5h-4z" fill="#f4c430"/>',
		haunted: '<circle cx="50" cy="13" r="9" fill="#f4c430"/><path d="M10 60V30h44v30z" fill="#6d5a8a"/><path d="M6 32l10-14h32l10 14z" fill="#3a2d57"/><path d="M22 34V14h16v20z" fill="#7d6a9c"/><path d="M18 16L30 1l12 15z" fill="#3a2d57"/><path d="M26 28v-6a4 4 0 0 1 8 0v6zM15 48v-8h8v8zM41 48v-8h8v8z" fill="#ffd34d"/><path d="M19 40v8M15 44h8M45 40v8M41 44h8" stroke="#3a2d57" stroke-width="1.5"/><path d="M23 60V46a9 9 0 0 1 18 0v14l-3-3-3 3-3-3-3 3-3-3z" fill="#fff"/><circle cx="29" cy="46" r="2" fill="#222"/><circle cx="35" cy="46" r="2" fill="#222"/><ellipse cx="32" cy="51" rx="2" ry="2.5" fill="#222"/>',
		helicopter: '<path d="M8 10h44" stroke="#5a6470" stroke-width="4" stroke-linecap="round"/><path d="M30 10v10" stroke="#5a6470" stroke-width="4"/><path d="M36 26l22-5v7l-22 9z" fill="#c8372d"/><path d="M54 12l8 6-2 14-6-4z" fill="#f4c430"/><path d="M6 34Q8 18 28 18q18 0 18 14 0 16-18 16T6 34z" fill="#e2574c"/><path d="M8 33q3-12 17-12v13z" fill="#cdeefb"/><circle cx="33" cy="28" r="5" fill="#cdeefb"/><path d="M8 38h36" stroke="#f4c430" stroke-width="4"/><path d="M20 47l-3 9M36 46l3 10" stroke="#5a6470" stroke-width="3"/><path d="M8 54q2 4 6 4h32" fill="none" stroke="#5a6470" stroke-width="4" stroke-linecap="round"/>',
		pony: '<path d="M4 60h56" stroke="#5fa84c" stroke-width="6" stroke-linecap="round"/><path d="M50 34q10 2 7 18-5-2-6-10z" fill="#5a3517"/><path d="M15 21l9-12q9 8 11 23H17z" fill="#b5703c"/><path d="M14 32l8-16 3-6 4 6 3 14h16q6 2 5 12l-1 16h-6l-2-13H28l-2 13h-6V38l-4-9-7 5-5-4 6-9 9-6z" fill="#b5703c"/><path d="M24 9q10 4 11 23l-7-2q1-10-5-15z" fill="#5a3517"/><circle cx="17" cy="21" r="1.8" fill="#222"/><path d="M32 29h14v9q-7 4-14 0z" fill="#e2574c"/><path d="M31 27q8 6 16 0v5H31z" fill="#f4c430"/><path d="M10 24l5 7M13 28l19 3" stroke="#e2574c" stroke-width="2"/>',
		bumpercar: '<path d="M46 6v32" stroke="#5a6470" stroke-width="3"/><path d="M40 4h14v4H40z" fill="#5a6470"/><path d="M50 1l-3 6h5l-5 8" fill="none" stroke="#f4c430" stroke-width="2.5"/><circle cx="33" cy="21" r="8" fill="#f3c38b"/><path d="M25 20q0-10 8-10t9 8z" fill="#8f2440"/><path d="M24 40q0-11 9-11t10 11z" fill="#7a4fc0"/><path d="M19 36l7-6" stroke="#23104d" stroke-width="4" stroke-linecap="round"/><path d="M6 48q0-12 14-12h28q8 0 9 12z" fill="#7cc36a"/><path d="M14 42h22" stroke="#fff" stroke-width="3" stroke-linecap="round"/><circle cx="51" cy="43" r="3" fill="#f4c430"/><rect x="2" y="47" width="60" height="10" rx="5" fill="#4a4560"/><path d="M8 52h48" stroke="#8d8aa0" stroke-width="2"/>',
		ferris: '<path d="M32 28L18 61h28z" fill="none" stroke="#5a6470" stroke-width="4" stroke-linejoin="round"/><circle cx="32" cy="28" r="21" fill="none" stroke="#17695f" stroke-width="3.5"/><path d="M32 7v42M11 28h42M17 13l30 30M47 13L17 43" stroke="#8d8aa0" stroke-width="2"/><circle cx="32" cy="28" r="4.5" fill="#f4c430"/><g fill="#e2574c"><circle cx="32" cy="7" r="5.5"/><circle cx="32" cy="49" r="5.5"/><circle cx="11" cy="28" r="5.5"/><circle cx="53" cy="28" r="5.5"/></g><g fill="#58b7dc"><circle cx="17" cy="13" r="5.5"/><circle cx="47" cy="43" r="5.5"/></g><g fill="#f4c430"><circle cx="47" cy="13" r="5.5"/><circle cx="17" cy="43" r="5.5"/></g>',
		loop: '<path d="M10 60V52M22 60V50M44 60V50M55 60V52" stroke="#8d8aa0" stroke-width="3"/><path d="M2 52h28q20 0 20-22a18 18 0 0 0-36 0q0 22 20 22h28" fill="none" stroke="#1f63b8" stroke-width="5"/><path d="M4 46h26q14 0 14-16a12 12 0 0 0-24 0q0 16 14 16h26" fill="none" stroke="#8fd4ef" stroke-width="2.5"/><path d="M22 16h20v8q-10 5-20 0z" fill="#e2574c"/><circle cx="27" cy="27" r="4" fill="#f3c38b"/><circle cx="37" cy="27" r="4" fill="#c98f5a"/><path d="M24 31l-3 5M40 31l3 5" stroke="#f3c38b" stroke-width="2.5" stroke-linecap="round"/>',
		coaster: '<path d="M6 60V30M16 60V18M26 60V26M36 60V44M46 60V42M56 60V28" stroke="#8d8aa0" stroke-width="3"/><path d="M6 44h20M6 58l10-20 10 20M36 58l10-10 10 10" fill="none" stroke="#c9b8e8" stroke-width="2"/><path d="M2 38Q14 2 26 26t16 18 20-24" fill="none" stroke="#1f63b8" stroke-width="5"/><g transform="translate(-4 2) rotate(62 27 24)"><path d="M14 11h26v9q-13 5-26 0z" fill="#e2574c"/><path d="M14 17h26" stroke="#f4c430" stroke-width="2.5"/><circle cx="20" cy="8" r="4" fill="#f3c38b"/><circle cx="32" cy="8" r="4" fill="#c98f5a"/></g>',
	},

	trams: { tram_acorn: "#a8642a" , tram_berry: "#b03a72" , tram_clover: "#3f8a3d" , tram_daisy: "#c98a00" },

	faces: {
		snail: '<path d="M10 48q0-8 9-8h15l6-14q9-2 9 8l-3 18H16q-6 0-6-4z" fill="#ffe0b8"/><circle cx="25" cy="33" r="14" fill="#c9a8f2"/><path d="M25 33q0-4 4-3 5 2 3 7-4 6-11 2-5-6-1-12 6-6 14-1" fill="none" stroke="#5a349c" stroke-width="3" stroke-linecap="round"/><path d="M42 26l-3-9M48 27l4-8" stroke="#ffe0b8" stroke-width="3" stroke-linecap="round"/><circle cx="39" cy="16" r="3" fill="#2b1a10"/><circle cx="52" cy="18" r="3" fill="#2b1a10"/><path d="M40 36q4 4 7 0" stroke="#7a4a20" stroke-width="2.5" fill="none" stroke-linecap="round"/>',
		toad: '<ellipse cx="32" cy="38" rx="19" ry="15" fill="#b7de8a"/><circle cx="20" cy="22" r="8" fill="#b7de8a"/><circle cx="44" cy="22" r="8" fill="#b7de8a"/><circle cx="20" cy="22" r="4.5" fill="#fff"/><circle cx="44" cy="22" r="4.5" fill="#fff"/><circle cx="21" cy="22" r="2.4" fill="#1c2b14"/><circle cx="43" cy="22" r="2.4" fill="#1c2b14"/><path d="M20 40q12 9 24 0" stroke="#2c5a1a" stroke-width="3" fill="none" stroke-linecap="round"/><circle cx="26" cy="31" r="2" fill="#7fb04e"/><circle cx="36" cy="29" r="2.5" fill="#7fb04e"/>',
		robin: '<ellipse cx="32" cy="34" rx="18" ry="19" fill="#8b5e3c"/><ellipse cx="32" cy="40" rx="12" ry="13" fill="#ffb08a"/><circle cx="25" cy="25" r="4.5" fill="#fff"/><circle cx="39" cy="25" r="4.5" fill="#fff"/><circle cx="26" cy="25" r="2.4" fill="#1d120a"/><circle cx="38" cy="25" r="2.4" fill="#1d120a"/><path d="M27 31h10l-5 8z" fill="#ffd23f"/><path d="M14 34q-8 6-4 13 7-2 8-7M50 34q8 6 4 13-7-2-8-7" fill="#6d4628"/><path d="M28 15q4-8 8 0" fill="#6d4628"/>',
		beetle: '<path d="M24 14l-6-9M40 14l6-9" stroke="#0a2340" stroke-width="3" stroke-linecap="round"/><path d="M12 30l-7-4M12 40H4M14 48l-6 6M52 30l7-4M52 40h8M50 48l6 6" stroke="#0a2340" stroke-width="3" stroke-linecap="round"/><ellipse cx="32" cy="38" rx="19" ry="19" fill="#9fd0ff"/><path d="M32 24v33" stroke="#0a2340" stroke-width="2.5"/><path d="M17 24q15-18 30 0-15 8-30 0z" fill="#0a2340"/><circle cx="26" cy="19" r="3.5" fill="#fff"/><circle cx="38" cy="19" r="3.5" fill="#fff"/><circle cx="26" cy="19" r="1.7" fill="#0a2340"/><circle cx="38" cy="19" r="1.7" fill="#0a2340"/><circle cx="23" cy="36" r="3" fill="#1f63b8"/><circle cx="41" cy="36" r="3" fill="#1f63b8"/><circle cx="25" cy="47" r="3" fill="#1f63b8"/><circle cx="39" cy="47" r="3" fill="#1f63b8"/>',
		hedgehog: '<path d="M6 46L10 34 7 26l9-2 1-9 9 3 6-8 6 8 9-3 1 9 9 2-3 8 4 12z" fill="#4e2c0a"/><path d="M14 46q0-20 18-20t18 20q-4 10-18 10T14 46z" fill="#ffdcae"/><circle cx="25" cy="39" r="3" fill="#24140a"/><circle cx="39" cy="39" r="3" fill="#24140a"/><ellipse cx="32" cy="45" rx="4" ry="3" fill="#24140a"/><path d="M27 50q5 4 10 0" stroke="#7a4a20" stroke-width="2.5" fill="none" stroke-linecap="round"/><circle cx="20" cy="45" r="2.5" fill="#f7a58c"/><circle cx="44" cy="45" r="2.5" fill="#f7a58c"/>',
		newt: '<path d="M18 26L8 16M16 32L4 30M18 38L8 44M46 26l10-10M48 32l12-2M46 38l10 6" stroke="#ff9ec4" stroke-width="5" stroke-linecap="round"/><ellipse cx="32" cy="33" rx="20" ry="17" fill="#ffd3e2"/><circle cx="23" cy="31" r="3.5" fill="#2a1220"/><circle cx="41" cy="31" r="3.5" fill="#2a1220"/><circle cx="24" cy="30" r="1.1" fill="#fff"/><circle cx="42" cy="30" r="1.1" fill="#fff"/><path d="M25 38q7 6 14 0" stroke="#a14a6e" stroke-width="2.5" fill="none" stroke-linecap="round"/><circle cx="18" cy="37" r="2.5" fill="#ff9ec4"/><circle cx="46" cy="37" r="2.5" fill="#ff9ec4"/><path d="M24 50q8 6 16 0l-3 8H27z" fill="#ffd3e2"/>',
	},

	// What grows on the lawn in the middle of the board.
	garden: {
		tree: '<ellipse cx="32" cy="58" rx="20" ry="4" fill="#000" opacity=".15"/><path d="M28 58V36h8v22z" fill="#8a5a2b"/><circle cx="32" cy="22" r="18" fill="#3f8f4a"/><circle cx="20" cy="30" r="11" fill="#4fa257"/><circle cx="44" cy="30" r="11" fill="#357c40"/><circle cx="26" cy="16" r="3" fill="#e2574c"/><circle cx="39" cy="22" r="3" fill="#e2574c"/><circle cx="21" cy="31" r="3" fill="#e2574c"/>',
		bush: '<ellipse cx="32" cy="56" rx="26" ry="4" fill="#000" opacity=".15"/><circle cx="18" cy="44" r="12" fill="#4fa257"/><circle cx="46" cy="44" r="12" fill="#357c40"/><circle cx="32" cy="36" r="15" fill="#3f8f4a"/><circle cx="24" cy="38" r="3" fill="#fff"/><circle cx="40" cy="34" r="3" fill="#fff"/><circle cx="33" cy="46" r="3" fill="#fff"/>',
		flowers: '<path d="M16 60V40M32 60V30M48 60V42" stroke="#357c40" stroke-width="3" stroke-linecap="round"/><g fill="#f29ac0"><circle cx="16" cy="32" r="5"/><circle cx="10" cy="37" r="5"/><circle cx="22" cy="37" r="5"/><circle cx="13" cy="43" r="5"/><circle cx="19" cy="43" r="5"/></g><g fill="#fff"><circle cx="32" cy="18" r="6"/><circle cx="25" cy="24" r="6"/><circle cx="39" cy="24" r="6"/><circle cx="28" cy="31" r="6"/><circle cx="36" cy="31" r="6"/></g><g fill="#a98be0"><circle cx="48" cy="34" r="5"/><circle cx="42" cy="39" r="5"/><circle cx="54" cy="39" r="5"/><circle cx="45" cy="45" r="5"/><circle cx="51" cy="45" r="5"/></g><g fill="#f4c430"><circle cx="16" cy="38" r="3.5"/><circle cx="32" cy="25" r="4"/><circle cx="48" cy="40" r="3.5"/></g>',
		pond: '<ellipse cx="32" cy="42" rx="30" ry="16" fill="#e9d6a6"/><ellipse cx="32" cy="42" rx="26" ry="12.5" fill="#58b7dc"/><path d="M14 46q5-3 9 0M42 36q5-3 9 0" stroke="#d5f0fb" stroke-width="2" fill="none" stroke-linecap="round"/><path d="M24 40q-4-1-5-5 9 4 14 0-1-8 5-9 6 0 6 6 0 13-11 13-7 0-9-5z" fill="#fff6e6"/><path d="M43 31l6 1-5 3z" fill="#f08a3c"/><circle cx="40" cy="30" r="1.4" fill="#223"/>',
		wheel: '<path d="M32 30L18 61h28z" fill="none" stroke="#c9b8e8" stroke-width="3"/><circle cx="32" cy="28" r="22" fill="none" stroke="#ffd34d" stroke-width="3"/><path d="M32 6v44M10 28h44M16.5 12.5l31 31M47.5 12.5l-31 31" stroke="#c9b8e8" stroke-width="1.5"/><circle cx="32" cy="28" r="4" fill="#ff8f7a"/><g fill="#8fe3d0"><circle cx="32" cy="6" r="4.5"/><circle cx="32" cy="50" r="4.5"/><circle cx="10" cy="28" r="4.5"/><circle cx="54" cy="28" r="4.5"/></g><g fill="#f6a8d8"><circle cx="16.5" cy="12.5" r="4.5"/><circle cx="47.5" cy="43.5" r="4.5"/><circle cx="47.5" cy="12.5" r="4.5"/><circle cx="16.5" cy="43.5" r="4.5"/></g>',
		balloons: '<path d="M18 26q2 20 14 34M32 22v38M46 28q-2 18-14 32" fill="none" stroke="#e8dcff" stroke-width="1.5"/><ellipse cx="17" cy="17" rx="10" ry="12" fill="#ff8f7a"/><ellipse cx="47" cy="19" rx="10" ry="12" fill="#8fe3d0"/><ellipse cx="32" cy="13" rx="10" ry="12" fill="#ffd34d"/>',
		bigtop: '<path d="M10 34h44v24H10z" fill="#ffe6cf"/><path d="M10 34h9v24h-9zM28 34h8v24h-8zM45 34h9v24h-9z" fill="#0f8f8c"/><path d="M4 36Q26 28 32 10q6 18 28 26z" fill="#ff8f7a"/><path d="M32 10q-3 18-10 24h20Q35 28 32 10z" fill="#ffe6cf"/><path d="M32 12V2l10 4-10 4" fill="#ffd34d" stroke="#ffd34d"/><path d="M26 58q0-14 6-16 6 2 6 16z" fill="#3a2a63"/>',
		lamp: '<circle cx="32" cy="14" r="13" fill="#ffd34d" opacity=".25"/><path d="M32 60V22" stroke="#1d1538" stroke-width="4"/><path d="M24 61h16" stroke="#1d1538" stroke-width="4" stroke-linecap="round"/><circle cx="32" cy="14" r="7" fill="#ffe89a"/><path d="M25 8h14l-7-5z" fill="#1d1538"/>',
		fountain: '<ellipse cx="32" cy="50" rx="29" ry="10" fill="#c9b8e8"/><ellipse cx="32" cy="48" rx="24" ry="7" fill="#58b7dc"/><path d="M29 48V28h6v20z" fill="#c9b8e8"/><ellipse cx="32" cy="28" rx="12" ry="4" fill="#e8dcff"/><path d="M32 26V10M32 12q-12 0-14 24M32 12q12 0 14 24" fill="none" stroke="#bfe9fa" stroke-width="3" stroke-linecap="round"/>',
	},

	coin: '<circle cx="32" cy="32" r="28" fill="#d99a00"/><circle cx="32" cy="32" r="22" fill="#ffd34d"/><path d="M32 19c5 7 9 10 9 16a9 9 0 0 1-18 0c0-6 4-9 9-16z" fill="#c78a00"/>',

	// Where the die's dots go, on the 64 square.
	dots: {
		1: [ [ 32 , 32 ] ],
		2: [ [ 19 , 19 ] , [ 45 , 45 ] ],
		3: [ [ 18 , 18 ] , [ 32 , 32 ] , [ 46 , 46 ] ],
		4: [ [ 19 , 19 ] , [ 45 , 19 ] , [ 19 , 45 ] , [ 45 , 45 ] ],
		5: [ [ 18 , 18 ] , [ 46 , 18 ] , [ 32 , 32 ] , [ 18 , 46 ] , [ 46 , 46 ] ],
		6: [ [ 19 , 16 ] , [ 45 , 16 ] , [ 19 , 32 ] , [ 45 , 32 ] , [ 19 , 48 ] , [ 45 , 48 ] ],
	},

	node( tag , attrs , children ) {
		const made = document.createElementNS( this.ns , tag );
		Object.entries( attrs || {} ).forEach( ( [ key , value ] ) => { if ( value != null ) made.setAttribute( key , String( value ) ); } );
		( children || [] ).forEach( ( child ) => made.appendChild( child ) );
		return made;
	},

	// One <symbol> for each picture, in a hidden <svg>, which every use points at.
	init() {
		const parts = [];
		const add = ( id , body ) => parts.push( '<symbol id="art-' + id + '" viewBox="0 0 64 64">' + body + "</symbol>" );
		Object.entries( this.spaces ).forEach( ( [ id , body ] ) => add( "space-" + id , body ) );
		Object.entries( this.symbols ).forEach( ( [ id , body ] ) => add( "symbol-" + id , '<g fill="currentColor">' + body + "</g>" ) );
		Object.entries( this.faces ).forEach( ( [ id , body ] ) => add( "face-" + id , body ) );
		Object.entries( this.garden ).forEach( ( [ id , body ] ) => add( "garden-" + id , body ) );
		add( "coin" , this.coin );
		const parsed = new DOMParser().parseFromString( '<svg xmlns="' + this.ns + '">' + parts.join( "" ) + "</svg>" , "image/svg+xml" );
		const sheet = document.importNode( parsed.documentElement , true );
		sheet.setAttribute( "class" , "art-sheet" );
		sheet.setAttribute( "aria-hidden" , "true" );
		document.body.appendChild( sheet );
	},

	// A tram is one picture in four colors.
	pictureOf( id ) { return id in this.trams ? "space-tram" : "space-" + id; },

	use( name , x , y , size , attrs ) {
		return this.node( "use" , Object.assign( { href: "#art-" + name , x: x , y: y , width: size , height: size } , attrs ) );
	},

	picture( name , classes , attrs ) {
		return this.node( "svg" , Object.assign( { viewBox: "0 0 64 64" , class: classes || "art" , "aria-hidden": "true" , focusable: "false" } , attrs ) , [ this.use( name , 0 , 0 , 64 ) ] );
	},

	// A space's picture as its layout names it, for inside another <svg>.
	image( image , size , attrs ) {
		if ( !image.startsWith( "art:" ) ) return this.node( "image" , Object.assign( { href: image , x: 0 , y: 0 , width: size , height: size } , attrs ) );
		const id = image.slice( 4 );
		return this.use( this.pictureOf( id ) , 0 , 0 , size , Object.assign( { color: this.trams[ id ] } , attrs ) );
	},

	// The same on its own.
	spaceImage( image , classes ) {
		return this.node( "svg" , { viewBox: "0 0 64 64" , class: classes || "art" , "aria-hidden": "true" , focusable: "false" } , [ this.image( image , 64 ) ] );
	},

	space( id , classes ) { return this.picture( this.pictureOf( id ) , classes , this.trams[ id ] ? { color: this.trams[ id ] } : {} ); },

	// The parts of a character on its color, for inside another <svg>.
	badge( character , x , y , size ) {
		const look = this.characters[ character ] || this.characters.snail;
		const half = size / 2;
		return [
			this.node( "circle" , { cx: x + half , cy: y + half , r: half , fill: "#ffffff" } ),
			this.node( "circle" , { cx: x + half , cy: y + half , r: half * 0.9 , fill: look.color } ),
			this.use( "face-" + character , x + size * 0.14 , y + size * 0.14 , size * 0.72 ),
		];
	},

	face( character , classes ) {
		return this.node( "svg" , { viewBox: "0 0 64 64" , class: classes || "art-face" , "aria-hidden": "true" , focusable: "false" } , this.badge( character , 0 , 0 , 64 ) );
	},

	symbol( group , classes ) {
		return this.picture( "symbol-" + this.groups[ group ].symbol , classes || "art" );
	},

	money( amount , classes ) {
		return Dom.el( "span" , { class: "money " + ( classes || "" ) , children: [ this.picture( "coin" , "money-coin" ) , Dom.el( "span" , { text: amount } ) ] } );
	},

	die( value ) {
		const face = this.node( "svg" , { viewBox: "0 0 64 64" , class: "die-face" , "aria-hidden": "true" , focusable: "false" } );
		this.dots[ value ].forEach( ( [ x , y ] ) => face.appendChild( this.node( "circle" , { cx: x , cy: y , r: 6 , fill: "currentColor" } ) ) );
		return face;
	},
};
