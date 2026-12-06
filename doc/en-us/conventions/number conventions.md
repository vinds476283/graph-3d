Numbers accept the following 4 forms: 
- Inline format, such as `3`, `1/2`, `sqrt(2)`, `sin(2)`; 
- $\rm\LaTeX$ format, such as `\frac{1}{2}`, `\sqrt{2}`, `\sin2`. When it compiles correctly, unnecessary braces may be omitted, for example `\frac12`, `\sqrt2`; 
- Wolfram Language code, such as `Sqrt[2]`, `Log[2]`, `Integrate[x,{x,1,2}]`; 
- The Greek letter `π`. 

Notes: 
- To use the natural constant $\mathrm e$, you must enter `\e`, `\mathrm{e}` or `\mathrm e`; otherwise it is parsed as the variable $e$; 
- If you want an exact value, keep it as is; if you want an approximate value, call [[approx|approx]]. Please simplify the value before entering it, otherwise it is recomputed every time the value is used, which may cause lag. 
- `log(x)`,  `\log x`, `Log[x]` are all treated as $\ln x$. 
