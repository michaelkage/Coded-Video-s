const fs=require("node:fs");
const path=require("node:path");
const wasmPath=path.resolve(process.argv[2]);
const nativePath=path.resolve(process.argv[3]);
const wasm=require(wasmPath);
const layers=new Float32Array([
  4,0,2,.8,.3,.3,238,116,24,.08,.12,.84,.32,.7,64,0,12,7,.65,
  6,0,2,.65,.2,.2,70,165,190,.05,.35,.9,.3,.8,32,0,0,0,.8,
  5,0,2,.85,.2,.2,255,255,255,.7,.1,.2,.25,0,0,0,0,0
]);
const actual=Buffer.from(wasm.render_frame_composited(.8,96,54,.62,.37,.21,.72,layers,"PARITY CHECK",new Uint8Array([30,200,255,255]),new Uint32Array([0,0,0,0,0,0,0,1,1])));
const expected=fs.readFileSync(nativePath);
if(actual.length!==expected.length)throw new Error(`frame size mismatch: WASM ${actual.length}, native ${expected.length}`);
let maxDiff=0,mismatches=0;
for(let i=0;i<actual.length;i++){const d=Math.abs(actual[i]-expected[i]);if(d>maxDiff)maxDiff=d;if(d>2)mismatches++;}
if(mismatches)throw new Error(`native/WASM frame mismatch: ${mismatches} channels differ by more than 2 (max delta ${maxDiff})`);
process.stdout.write(`native/WASM parity passed: ${actual.length/4} pixels, max channel delta ${maxDiff}\n`);
