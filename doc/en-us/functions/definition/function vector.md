## Purpose
Defines a vector.

## Abbreviation
None.

## Syntax
`vector <vector> <name>`

## Parameters
This function takes 2 parameters:

| Parameter | Data type | Description                                              | Status  | Default |
| ---- | ---- | ----------------------------------------------- | --- | --- |
| 1    | string | Content of the vector, the same as the [[coordinate conventions|coordinate conventions]]. | Required | Required parameters have no default.   |
| 2    | string | Name of the vector, see [[identifier conventions|identifier conventions]]. | Required | Required parameters have no default.   |

## Example
Input:
`vector (1,2,3) a`

Effect:
Defines the vector $\vec a=\left( 1,2,3 \right)$.

## Warnings and Errors

### Warning

| Warning message | Cause | Suggested fix |
| ---- | ---- | --- |
| `This vector has already been defined by <identifier>.` | This vector has exactly the same value as `<identifier>`. | Check whether this is intended.  |

### Error

| Error message | Cause | Suggested fix |
| ---- | ---- | --- |
| `Missing parameter 1.` | Required parameter 1 was not provided. | Check how parameter 1 is filled in. |
| `Missing parameter 2.` | Required parameter 2 was not provided. | Check how parameter 2 is filled in. |
| `Parameter 1 is invalid.` | The content of parameter 1 does not match the [[coordinate conventions|coordinate conventions]]. | Check how parameter 1 is filled in. |
| `Parameter 2 is invalid.` | The content of parameter 2 does not match the [[identifier conventions|identifier conventions]].  | Check how parameter 2 is filled in.  |

## Notes
The content of a vector is stored as a string and is not precomputed.
