## Purpose
A `for` loop: executes all the content inside, one after another. A single command may contain at most one `for` feature.

## Syntax
`{for|<first content>|[second content]|[third content]|...}`

## Parameters
This function takes an arbitrary number of parameters:

| Parameter | Data type | Description | Status | Default |
| ---- | ---- | ----------------------------------------------- | --- | --- |
| any | string | Arbitrary content | The first is required, the rest are optional | Empty |

## Example

Input 1:
[[delete|delete]]
`d p {for|A|B|C}`

Effect 1:
Executes `d p A`, `d p B` and `d p C` in order.

Input 2:
[[variable|variable]]
`v {for|1 a|2 b|b-2 c}`

Effect 2:
Executes `v 1 a`, `v 2 b` and `v b-2 c` in order.

## Notes
None.
