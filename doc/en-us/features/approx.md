## Purpose
Approximate a value. 

## Syntax
`{approx|<code>|[precision]|[rounding rule]|[resulting data type]}`

## Parameters
This function takes 4 parameters: 

| Parameter | Data type | Description | Status | Default |
| ---- | ---- | ----------------------------------------------- | --- | --- |
| 1 | string | The value to approximate; see [[number conventions|number conventions]]. | Required | Required parameters have no default. |
| 2 | u128 | Number of significant digits to keep.  | Optional | `3` |
| 3 | u8 | Rounding rule: `0` rounds down, `1` rounds up, `2` rounds half up, `3` rounds half to even. | Optional | `0` |
| 4 | string | Resulting data type; only `f32` and `f64` are accepted. | Optional | `f64` |

## Example

Input 1:
[[variable|variable]]
`v a {approx|\sqrt{2}|4|2|f32}`

Effect 1: 
Define variable $a=1.414$,  stored as data type `f32`. 

Input 2: 
[[variable|variable]]
`v a {approx|Log[3]|5||f64}`

Effect 2: 
Define variable $a=1.0986$,  stored as data type `f64`. 

Input 3: 
[[point|point]]
`p {approx|Log[3]},1,2`

Effect 3: 
Define point $A~\left( 1.09,1,2 \right)$, where the $x$ coordinate $1.09$ is stored as data type `f64`. 

## Notes
None. 
