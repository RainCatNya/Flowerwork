<template>
    <div class="std-layout" style="font-size: 28px; font-family: XNSFengTangHaiYanWei; flex-direction: column;;">
        <div style=" margin-bottom: 20px; text-align: center;"><p>Stardrop！</p>
        <p>今天你在想些什么呐？</p></div>
        <div class="card-layout">
            <button>
                <svg viewBox="0 0 512 512" fill="none" stroke="currentColor" stroke-width="2" stroke-linejoin="round" stroke-linecap="round"><path d="M206 201L251 88L301 200L424 213L331 286L370 386L280 349L252 429L222 348L134 382L177 281L87 212Z"/><path d="M254 258L206 201M254 258L251 88M254 258L301 200M254 258L424 213M254 258L331 286M254 258L370 386M254 258L280 349M254 258L252 429M254 258L222 348M254 258L134 382M254 258L177 281M254 258L87 212"/></svg>
                <label>捕捉思绪</label>
            </button>
            <button id="spec" style="--clr: #ff5555">
                <svg viewBox="0 0 512 512" fill="none" stroke="currentColor" stroke-width="2" stroke-linejoin="round" stroke-linecap="round"><path d="M206 201L251 88L301 200L424 213L331 286L370 386L280 349L252 429L222 348L134 382L177 281L87 212Z"/><path d="M254 258L206 201M254 258L251 88M254 258L301 200M254 258L424 213M254 258L331 286M254 258L370 386M254 258L280 349M254 258L252 429M254 258L222 348M254 258L134 382M254 258L177 281M254 258L87 212"/></svg>
                <label>焦虑..</label>
            </button>
        </div>
    </div>
</template>
<style>
.card-layout {
	display: flex;
	gap: 10px
} .card-layout button {
	display: flex;
	flex-direction: column;
	align-items: center;
	justify-content: center;
	height: 100%;
	min-width: 150px;
	min-height: 150px;
	background-color: #3a3a3a;
	border: none;
	border-radius: 50px;
} .card-layout button:hover {
	background-color: #565453;
	border: 2px solid #fff;
} .card-layout button svg {
	color: #b0b0b0;
	max-width: 80px;
	max-height: 80px;
} .card-layout button:hover svg {
	color: #fff;
}.card-layout button label{
	color: #b0b0b0;
	font-family: XNSFengTangHaiYanWei;
	font-size: 20px
} .card-layout button:hover label{
	color: white;
}

#spec:hover { border: 2px solid var(--clr); }
#spec:hover svg, #spec:hover label { color: var(--clr) }
</style>