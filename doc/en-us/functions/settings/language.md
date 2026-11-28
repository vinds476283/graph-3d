## Purpose
Change the language.

## Abbreviation
- `lang` = `language`

## Syntax
`language <language>`

## Parameters
This function takes 1 parameter:

| Parameter | Data type | Description | Status  | Default |
| ---- | ---- | --- | --- | --- |
| 1    | String | Language code, see the table below. | Required | Required parameters have no default. |

Language code table:

| Language | Code | Status |
| --- | --- | --- |
| 中文 (大陆简体) | zh-cn | Supported |
| 中文 (香港繁體) | zh-hk | Not supported yet |
| 中文 (臺灣正體) | zh-tw | Not supported yet |
| English (United States) | en-us | Supported |
| English (United Kingdom) | en-uk | Not supported yet |

## Example
Input:
`lang zh-cn`

Effect:
Change the language of this software on this computer to 中文 (大陆简体).

## Warnings and Errors

### Warning

| Warning message | Cause | Suggested fix |
| ---- | ---- | --- |
| `The language is unchanged.` | The language in use is the same as the requested language. | Check whether this is expected. |

### Error
| Error message | Cause | Suggested fix |
| ---- | ---- | --- |
| `Missing parameter 1.` | Required parameter 1 was not provided. | Check how parameter 1 is filled in. |
| `Parameter 1 is invalid.` | Parameter 1 does not match any supported language code. | Check how parameter 1 is filled in. |

## Notes
None.

