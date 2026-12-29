# Monopoly Junior API

Every route this server answers, apart from the pages at /login/*, /join/*, /i/{scope} and /docs/*. Generated from the code by scripts/api_docs.sh: an app's own routes get their docs the same way, and a test fails until they do.

This file is generated: do not edit it. Change the docs next to the handlers and run `scripts/api_docs.sh`.

## Contents

- [Calling the API](#calling-the-api)
- [Errors](#errors)
- [Account](#account)
- [Sign-in](#sign-in)
- [API keys](#api-keys)
- [Files](#files)
- [Admin](#admin)
- [Invite links](#invite-links)
- [Owner](#owner)
- [Webhooks](#webhooks)
- [Monitoring](#monitoring)
- [Chat](#chat)
- [Games](#games)
- [Instances](#instances)
- [Live calls](#live-calls)
- [Messages](#messages)
- [Yes or no play](#yes-or-no-play)
- [Schemas](#schemas)

## Calling the API

| Way in | How |
|---|---|
| Browser session | A browser session. Its POSTs carry csrf_token in the body. The cookie's name is server.cookie_name, with the __Host- prefix while server.secure_cookies is on. |
| API key | An API key, as Authorization: Bearer <id>.<secret>. |

## Errors

An error reply is a JSON object whose `error` says what went wrong.

| Status | Meaning | Body |
|---|---|---|
| 400 | The request was refused as it stands. | [`Error`](#error) |
| 401 | Not signed in. | [`Error`](#error) |
| 403 | Not allowed, or a bad csrf_token. | [`Error`](#error) |
| 404 | No such thing, or this feature is switched off. | [`Error`](#error) |
| 409 | The record has moved on: an undo too late, or a stale edit. | [`Error`](#error) |
| 410 | Gone for good: an instance that was deleted. | [`Error`](#error) |
| 413 | Over a size or storage limit. | [`Error`](#error) |
| 429 | Too many requests. | [`Error`](#error) |
| 503 | In maintenance mode, or the instance is being restored. Retry-After says when to try again. | [`Maintenance`](#maintenance) |

## Account

| Method | Path | Summary | Who may call |
|---|---|---|---|
| POST | [`/api/account/avatar`](#post-apiaccountavatar) | Set your avatar | browser session or API key, anyone signed in |
| POST | [`/api/account/avatar/clear`](#post-apiaccountavatarclear) | Remove your avatar | browser session or API key, anyone signed in |
| POST | [`/api/account/avatar/image`](#post-apiaccountavatarimage) | Upload an avatar picture | browser session or API key, anyone signed in |
| POST | [`/api/account/login-link`](#post-apiaccountlogin-link) | A login link for yourself | browser session or API key, anyone signed in |
| POST | [`/api/account/login-link/cancel`](#post-apiaccountlogin-linkcancel) | Stop your own login link working | browser session or API key, anyone signed in |
| POST | [`/api/account/password`](#post-apiaccountpassword) | Set or clear your password | browser session only, anyone signed in |
| POST | [`/api/account/pin`](#post-apiaccountpin) | Set or clear your PIN | browser session only, anyone signed in |
| POST | [`/api/account/play`](#post-apiaccountplay) | Change your board settings | browser session or API key, anyone signed in |
| POST | [`/api/account/rename`](#post-apiaccountrename) | Rename your account | browser session or API key, anyone signed in |
| GET | [`/api/account/sessions`](#get-apiaccountsessions) | Your signed-in devices | browser session or API key, anyone signed in |
| POST | [`/api/account/sessions/revoke-others`](#post-apiaccountsessionsrevoke-others) | Sign out every other device | browser session or API key, anyone signed in |
| POST | [`/api/account/sessions/{session_id}/label`](#post-apiaccountsessionssession_idlabel) | Name one of your devices | browser session or API key, anyone signed in |
| POST | [`/api/account/sessions/{session_id}/revoke`](#post-apiaccountsessionssession_idrevoke) | Sign out one of your devices | browser session or API key, anyone signed in |
| POST | [`/api/account/shortcuts`](#post-apiaccountshortcuts) | Change your keyboard shortcuts | browser session or API key, anyone signed in |
| POST | [`/api/account/theme`](#post-apiaccounttheme) | Pick your theme | browser session or API key, anyone signed in |
| POST | [`/api/account/themes`](#post-apiaccountthemes) | Replace your own themes | browser session or API key, anyone signed in |
| POST | [`/api/account/two-factor/confirm`](#post-apiaccounttwo-factorconfirm) | Turn two-factor on | browser session only, anyone signed in |
| POST | [`/api/account/two-factor/disable`](#post-apiaccounttwo-factordisable) | Turn two-factor off | browser session only, anyone signed in |
| POST | [`/api/account/two-factor/start`](#post-apiaccounttwo-factorstart) | Begin two-factor setup | browser session only, anyone signed in |
| GET | [`/api/account/view-links`](#get-apiaccountview-links) | Your view links | browser session only, anyone signed in |
| POST | [`/api/account/view-links`](#post-apiaccountview-links) | Make a view link to your account | browser session only, anyone signed in |
| POST | [`/api/account/view-links/{link_id}/revoke`](#post-apiaccountview-linkslink_idrevoke) | Stop one of your view links | browser session only, anyone signed in |
| POST | [`/api/bulk/account/sessions/revoke`](#post-apibulkaccountsessionsrevoke) | Sign out one of your devices, for many at once | browser session or API key, anyone signed in |
| GET | [`/api/changes`](#get-apichanges) | Hear when what a page shows has changed | browser session only, anyone signed in |
| GET | [`/api/language`](#get-apilanguage) | The UI's text | anyone |
| POST | [`/api/logout`](#post-apilogout) | Sign out | browser session or API key, anyone signed in |
| POST | [`/api/logs/events`](#post-apilogsevents) | Record what happened on the page | browser session or API key, anyone signed in |
| GET | [`/api/me`](#get-apime) | Who am I | browser session or API key, anyone signed in |
| GET | [`/api/team`](#get-apiteam) | List team | browser session or API key, anyone signed in |
| GET | [`/api/whoami`](#get-apiwhoami) | Who am I, in short | browser session or API key, anyone signed in |

### POST /api/account/avatar

Set your avatar

An icon or an emoji on one of 12 colors. It replaces a picture.

|  |  |
|---|---|
| Who may call | browser session or API key, anyone signed in |
| MCP tool | [`set_avatar`](mcp.md#set_avatar) |
| Errors | 400, 401, 403, 429, 503 |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `color` | integer | no | 0 to 11; default `0` | The background: 0 to 11. |
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |
| `emoji` | string or null | no |  | For an emoji: a single emoji. |
| `icon` | string or null | no |  | For an icon: one the account screen offers, a Bootstrap icon's name without bi-, such as star-fill. |
| `kind` | string | yes | one of `icon`, `emoji` |  |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `ok` | boolean | yes |  |  |
| `person` | [`Person`](#person) | yes |  | You, with the avatar as it is now. |

### POST /api/account/avatar/clear

Remove your avatar

Back to your initials.

|  |  |
|---|---|
| Who may call | browser session or API key, anyone signed in |
| MCP tool | [`clear_avatar`](mcp.md#clear_avatar) |
| Errors | 400, 401, 403, 429, 503 |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `ok` | boolean | yes |  |  |
| `person` | [`Person`](#person) | yes |  | You, with the avatar as it is now. |

### POST /api/account/avatar/image

Upload an avatar picture

The body is a PNG of at most 2048 by 2048 pixels, within server.body_limit_bytes. It is cropped to a square and kept at 128 by 128; nothing else from the file is kept. A browser session sends its csrf token in the X-CSRF-Token header.

|  |  |
|---|---|
| Who may call | browser session or API key, anyone signed in |
| MCP tool | None, HTTP only: Picture bytes: MCP messages are JSON. Send the file to this address with the same key. |
| Errors | 400, 401, 403, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `X-CSRF-Token` | header | string | no |  | From GET /api/me. Browser sessions only. |

**Request body**

Raw bytes, as `application/octet-stream`.

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `ok` | boolean | yes |  |  |
| `person` | [`Person`](#person) | yes |  | You, with the avatar as it is now. |

### POST /api/account/login-link

A login link for yourself

A link that signs your own account in on a browser or another device. An API key may ask only if your account let it, from a browser session (POST /api/keys/{key_id}/sign-in); its link works once, for at most 15 minutes.

|  |  |
|---|---|
| Who may call | browser session or API key, anyone signed in |
| MCP tool | [`create_my_login_link`](mcp.md#create_my_login_link) |
| Errors | 400, 401, 403, 429, 503 |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |
| `expires_in_minutes` | integer or null | no | 0 to 525600 | 0 never expires. Default auth.login_token_ttl_seconds for a link that works once, auth.multi_use_login_token_ttl_seconds otherwise. |
| `max_uses` | integer or null | no | 0 to 1000 | Sign-ins the link allows: 1-1000, or 0 for unlimited. Default 1. |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `expires_at` | string (date-time) or null | yes |  | null when it never expires. |
| `expires_in_seconds` | integer | yes |  | 0 when it never expires. |
| `login_path` | string | yes |  | Path of the login link. A credential: treat it like a password. |
| `max_uses` | integer | yes |  | 0 when unlimited. |
| `unlimited` | boolean | yes |  |  |

### POST /api/account/login-link/cancel

Stop your own login link working

Void your account's live login link without making a new one. Devices it already signed in stay signed in. Answers with removed: 0 or 1.

|  |  |
|---|---|
| Who may call | browser session or API key, anyone signed in |
| MCP tool | [`cancel_my_login_link`](mcp.md#cancel_my_login_link) |
| Errors | 400, 401, 403, 429, 503 |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `ok` | boolean | yes |  |  |
| `removed` | integer | yes |  | Links removed: 0 or 1. |

### POST /api/account/password

Set or clear your password

|  |  |
|---|---|
| Who may call | browser session only, anyone signed in |
| Errors | 400, 401, 403, 404, 409, 429, 503 |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `code` | string | no |  |  |
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |
| `password_digest` | string | yes |  |  |
| `username` | string | yes |  |  |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `has_password` | boolean | yes |  |  |
| `ok` | boolean | yes |  |  |

### POST /api/account/pin

Set or clear your PIN

|  |  |
|---|---|
| Who may call | browser session only, anyone signed in |
| Errors | 400, 401, 403, 404, 429, 503 |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |
| `pin` | string | yes |  |  |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `has_pin` | boolean | yes |  |  |
| `ok` | boolean | yes |  |  |

### POST /api/account/play

Change your board settings

Change how the table looks, moves and sounds for you; what is left out stays. Nobody else's table changes, unless an admin mirrors your settings. Your open pages show it at once.

|  |  |
|---|---|
| Who may call | browser session or API key, anyone signed in |
| MCP tool | [`set_play_settings`](mcp.md#set_play_settings) |
| Errors | 400, 401, 403, 429, 503 |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `band` | [`BoardBand`](#boardband) | no |  |  |
| `coins` | boolean | no |  | Show a coin beside each price. |
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |
| `edges` | [`BoardEdges`](#boardedges) | no |  |  |
| `ground` | [`BoardGround`](#boardground) | no |  |  |
| `hide_players` | boolean | no |  | Leave the players off the bar across the top; the side panel still lists them. |
| `middle` | [`BoardMiddle`](#boardmiddle) | no |  |  |
| `motion` | [`BoardMotion`](#boardmotion) | no |  |  |
| `names` | boolean | no |  | Show the names on the spaces where there is room. |
| `other_pictures` | boolean | no |  | Show pictures on all the other spaces. |
| `prices` | boolean | no |  | Show what each space costs. |
| `property_pictures` | boolean | no |  | Show pictures on the spaces somebody can own as part of a pair. |
| `shape` | [`BoardShape`](#boardshape) | no |  |  |
| `sound` | boolean | no |  | Play sound effects. |
| `symbols` | boolean | no |  | Show each pair's symbol on its color. |
| `tints` | boolean | no |  | Give the special spaces, such as the corners, a color of their own. |
| `upright_top` | boolean | no |  | With the color toward the middle, keep what is on the top row upright instead of upside down. |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `ok` | boolean | yes |  |  |
| `play` | [`PlaySettings`](#playsettings) | yes |  |  |

### POST /api/account/rename

Rename your account

Change your own display name (1-80 characters). expect, when given, is the name you think it has now; if someone changed it meanwhile the rename is refused with the current name, so nothing is overwritten unseen.

|  |  |
|---|---|
| Who may call | browser session or API key, anyone signed in |
| MCP tool | [`rename_account`](mcp.md#rename_account) |
| Errors | 400, 401, 403, 409, 429, 503 |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |
| `display_name` | string | yes | 1 to 80 characters |  |
| `expect` | string or null | no |  |  |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `display_name` | string | yes |  |  |
| `ok` | boolean | yes |  |  |

### GET /api/account/sessions

Your signed-in devices

Where your account is signed in, a page at a time: id, when it started and was last seen, the browser, and the name you gave it. Through an API key no device is current. next is the offset of the following page, or null on the last one.

|  |  |
|---|---|
| Who may call | browser session or API key, anyone signed in |
| MCP tool | [`list_my_sessions`](mcp.md#list_my_sessions) |
| Errors | 400, 401, 403, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `limit` | query | integer | no | 1 to 1000; default `200` | Rows to return. Default 200. |
| `offset` | query | integer | no | at least 0 | Rows to skip: the next value of the previous page. |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `next` | integer or null | yes |  | Offset of the next page, or null on the last one. |
| `sessions` | array of [`Session`](#session) | yes |  |  |
| `total` | integer | yes |  |  |

### POST /api/account/sessions/revoke-others

Sign out every other device

|  |  |
|---|---|
| Who may call | browser session or API key, anyone signed in |
| MCP tool | [`revoke_my_other_sessions`](mcp.md#revoke_my_other_sessions) |
| Errors | 400, 401, 403, 429, 503 |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `ok` | boolean | yes |  |  |
| `removed` | integer | yes |  |  |

### POST /api/account/sessions/{session_id}/label

Name one of your devices

Give one of your devices a name (at most 80 characters; empty clears it). expect, when given, is the name you think it has now.

|  |  |
|---|---|
| Who may call | browser session or API key, anyone signed in |
| MCP tool | [`label_my_session`](mcp.md#label_my_session) |
| Errors | 400, 401, 403, 404, 409, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `session_id` | path | string | yes |  | The device's id, from GET /api/account/sessions or GET /api/admin/users/{user_id}/sessions (list_my_sessions or admin_list_user_sessions over MCP). |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |
| `expect` | string or null | no |  | The name you think it has. Answers 409 if it has another. |
| `label` | string | yes | at most 80 characters | At most 80 characters. |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `label` | string | yes |  |  |
| `ok` | boolean | yes |  |  |

### POST /api/account/sessions/{session_id}/revoke

Sign out one of your devices

End one of your signed-in sessions; that browser has to sign in again.

|  |  |
|---|---|
| Who may call | browser session or API key, anyone signed in |
| MCP tool | [`revoke_my_session`](mcp.md#revoke_my_session) |
| Errors | 400, 401, 403, 404, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `session_id` | path | string | yes |  | The device's id, from GET /api/account/sessions or GET /api/admin/users/{user_id}/sessions (list_my_sessions or admin_list_user_sessions over MCP). |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `ok` | boolean | yes |  |  |

### POST /api/account/shortcuts

Change your keyboard shortcuts

Replace your changed keyboard shortcuts: action name to binding, such as "search": "Mod+K" (Mod is Cmd on a Mac, Ctrl elsewhere). Send the whole set; an empty binding switches a key off, and {} puts every key back to its default.

|  |  |
|---|---|
| Who may call | browser session or API key, anyone signed in |
| MCP tool | [`set_shortcuts`](mcp.md#set_shortcuts) |
| Errors | 400, 401, 403, 429, 503 |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |
| `shortcuts` | map of string | yes |  | Action name to binding, such as "search": "Mod+K". Mod is Cmd on a Mac and Ctrl elsewhere. Only changed shortcuts are listed; an empty binding switches that key off. Replaces the whole set; {} puts every key back to its default. |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `ok` | boolean | yes |  |  |
| `shortcuts` | map of string | yes |  |  |

### POST /api/account/theme

Pick your theme

Switch to another theme from your list (or the defaults), by its id.

|  |  |
|---|---|
| Who may call | browser session or API key, anyone signed in |
| MCP tool | [`set_theme`](mcp.md#set_theme) |
| Errors | 400, 401, 403, 429, 503 |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |
| `theme_id` | string | yes |  | A theme's id. Empty for the first in the list. |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `ok` | boolean | yes |  |  |
| `theme_id` | string | yes |  |  |

### POST /api/account/themes

Replace your own themes

Replace your whole list of color themes (1 to 40) and pick the one you use. themes: null goes back to following the app's defaults. A theme is the Theme schema in the API reference (config/api.json): id, name, mode light|dark, accent, second, and optional colors as #rrggbb.

|  |  |
|---|---|
| Who may call | browser session or API key, anyone signed in |
| MCP tool | [`set_themes`](mcp.md#set_themes) |
| Errors | 400, 401, 403, 429, 503 |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `builtins` | integer | no |  | Which built-in themes this list has seen: the highest since in Theme.builtIn (static/js/theme.js) when it was saved. Built-in themes added after that join the list the browser shows. Left out: 0, the first ones. |
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |
| `theme_id` | string | no |  | The theme you use. |
| `themes` | array of [`Theme`](#theme) or null | no |  | Your whole list, 1 to 40 themes. null goes back to following the app's defaults. |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `ok` | boolean | yes |  |  |
| `theme_id` | string | yes |  |  |
| `themes` | array of [`Theme`](#theme) or null | yes |  | What you now see; null while the built-in themes apply. |
| `themes_builtins` | integer | yes |  | Which built-in themes that list has seen (see builtins on POST /api/account/themes). |
| `themes_custom` | boolean | yes |  |  |

### POST /api/account/two-factor/confirm

Turn two-factor on

|  |  |
|---|---|
| Who may call | browser session only, anyone signed in |
| Errors | 400, 401, 403, 404, 409, 429, 503 |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `code` | string | yes |  |  |
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `recovery_codes` | array of string | yes |  |  |

### POST /api/account/two-factor/disable

Turn two-factor off

|  |  |
|---|---|
| Who may call | browser session only, anyone signed in |
| Errors | 400, 401, 403, 404, 409, 429, 503 |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `code` | string | yes |  |  |
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `ok` | boolean | yes |  |  |

### POST /api/account/two-factor/start

Begin two-factor setup

|  |  |
|---|---|
| Who may call | browser session only, anyone signed in |
| Errors | 400, 401, 403, 404, 409, 429, 503 |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `secret` | string | yes |  |  |

### GET /api/account/view-links

Your view links

|  |  |
|---|---|
| Who may call | browser session only, anyone signed in |
| Errors | 401, 403, 429, 503 |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `links` | array of [`ViewLink`](#viewlink) | yes |  | Newest first, revoked and expired ones included for 30 days. |

### POST /api/account/view-links

Make a view link to your account

A link that shows your account to whoever opens it, read-only, with no sign-in. It lasts 7 days and any number of visits unless you say otherwise. The path is shown only now.

|  |  |
|---|---|
| Who may call | browser session only, anyone signed in |
| Errors | 400, 401, 403, 429, 503 |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `auto_open` | boolean | no |  | Open the view as soon as the link is visited, without the visitor pressing Open view. Needs max_uses 0 (unlimited). Default false. |
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |
| `expires_in_minutes` | integer or null | no | 0 to 525600 | 0 never expires. Default 10080 (7 days). |
| `label` | string | no | at most 80 characters | What the link is for, shown in the list of links. At most 80 characters. |
| `max_uses` | integer or null | no | 0 to 1000 | Visits the link allows: 1-1000, or 0 (the default) for unlimited. |
| `show_banner` | boolean | no |  | Show the visitor a banner saying whose account this is, read-only, with a Stop viewing button. Default false: the view is read-only either way, with nothing saying so. |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `link` | [`ViewLink`](#viewlink) | yes |  |  |
| `view_path` | string | yes |  | Path of the view link. Anyone holding it sees the account read-only: treat it like a password. Shown only now. |

### POST /api/account/view-links/{link_id}/revoke

Stop one of your view links

The link stops working, and every view it has open ends.

|  |  |
|---|---|
| Who may call | browser session only, anyone signed in |
| Errors | 400, 401, 403, 404, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `link_id` | path | string | yes | 1 to 64 characters | The link's id, from the list of the account's view links. |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `ended` | integer | yes |  | Views it had open, now ended. |
| `link` | [`ViewLink`](#viewlink) | yes |  |  |

### POST /api/bulk/account/sessions/revoke

Sign out one of your devices, for many at once

Runs POST /api/account/sessions/{session_id}/revoke once per item: items holds each one's id and fields, shared the fields they have in common (an item's own win). Each runs as that route would, in order, and one failing does not stop the rest; the reply says how each went. At most 100 items.

|  |  |
|---|---|
| Who may call | browser session or API key, anyone signed in |
| MCP tool | [`revoke_my_session_bulk`](mcp.md#revoke_my_session_bulk) |
| Errors | 400, 401, 403, 429, 503 |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |
| `items` | array of object | yes |  | One entry per thing to change: its id, and any field that differs from shared. |
| `items[].session_id` | string | yes |  | The device's id, from GET /api/account/sessions or GET /api/admin/users/{user_id}/sessions (list_my_sessions or admin_list_user_sessions over MCP). |
| `shared` | object | no |  | Fields every item gets, unless the item sets its own. |

**Reply 200**: Success

[`BulkReply`](#bulkreply).

### GET /api/changes

Hear when what a page shows has changed

|  |  |
|---|---|
| Who may call | browser session only, anyone signed in |
| Errors | 400, 401, 403, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `topics` | query | string | no |  | The topics this page watches, comma-separated: lower-case words like jobs or files, at most 32. |

**Reply 200**: Success

Text, as `text/event-stream`.

### GET /api/language

The UI's text

|  |  |
|---|---|
| Who may call | anyone |
| Errors | 429, 503 |

**Reply 200**: Success

An empty object.

### POST /api/logout

Sign out

|  |  |
|---|---|
| Who may call | browser session or API key, anyone signed in |
| MCP tool | None, HTTP only: Ends a browser session; a key has none to end. |
| Errors | 400, 401, 403, 429, 503 |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `ok` | boolean | yes |  |  |

### POST /api/logs/events

Record what happened on the page

|  |  |
|---|---|
| Who may call | browser session or API key, anyone signed in |
| MCP tool | None, HTTP only: The browser's own activity reports (track.js), not an action. |
| Errors | 400, 401, 403, 404, 429, 503 |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |
| `events` | array of object | yes |  |  |
| `tab` | string | yes |  |  |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `accepted` | integer | yes |  |  |

### GET /api/me

Who am I

The account this API key belongs to, the role it acts with (role -- never higher than the key's own scope), and the account's own role.

|  |  |
|---|---|
| Who may call | browser session or API key, anyone signed in |
| MCP tool | None, HTTP only: whoami has the short form, and all of this with full. |
| Errors | 401, 429, 503 |

**Reply 200**: Success

[`Me`](#me).

### GET /api/team

List team

People with an active account, a page at a time: id and display name.

|  |  |
|---|---|
| Who may call | browser session or API key, anyone signed in |
| MCP tool | [`list_team`](mcp.md#list_team) |
| Errors | 400, 401, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `limit` | query | integer | no | 1 to 1000; default `200` | Rows to return. Default 200. |
| `offset` | query | integer | no | at least 0 | Rows to skip: the next value of the previous page. |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `members` | array of [`Member`](#member) | yes |  |  |
| `next` | integer or null | yes |  | Offset of the next page, or null on the last one. |
| `total` | integer | yes |  |  |

### GET /api/whoami

Who am I, in short

The account you are signed in to: its id, name and role.

|  |  |
|---|---|
| Who may call | browser session or API key, anyone signed in |
| MCP tool | [`whoami`](mcp.md#whoami) |
| Errors | 400, 401, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `full` | query | boolean | no | default `false` | Also send everything GET /api/me has, in me: themes, shortcuts, play settings and what is switched on. |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `id` | integer | yes |  |  |
| `me` | [`Me`](#me) | no |  |  |
| `name` | string | yes |  | The account's name. |
| `role` | string | yes | one of `instance_admin`, `admin`, `user`, `viewer` | The role this key acts with. Never higher than the account's. |
| `say_names` | array of string | yes |  | The names to say out loud: the account's own and its nicknames, as its yes or no settings have them. |

## Sign-in

| Method | Path | Summary | Who may call |
|---|---|---|---|
| POST | [`/api/login`](#post-apilogin) | Redeem a login link | anyone |
| GET | [`/api/login/options`](#get-apiloginoptions) | What sign-in offers | anyone |
| POST | [`/api/login/password`](#post-apiloginpassword) | Sign in with a password | anyone |
| POST | [`/api/login/two-factor`](#post-apilogintwo-factor) | Finish a sign-in with a code | anyone |
| POST | [`/api/view`](#post-apiview) | Open a view link | anyone |

### POST /api/login

Redeem a login link

|  |  |
|---|---|
| Who may call | anyone |
| Errors | 400, 403, 429, 503 |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `credential` | string | yes |  |  |

**Reply 200**: Success

[`SignIn`](#signin).

### GET /api/login/options

What sign-in offers

|  |  |
|---|---|
| Who may call | anyone |
| Errors | 429, 503 |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `passwords` | boolean | yes |  |  |
| `salt` | string | no |  |  |
| `two_factor` | boolean | yes |  |  |

### POST /api/login/password

Sign in with a password

|  |  |
|---|---|
| Who may call | anyone |
| Errors | 400, 403, 404, 429, 503 |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `password_digest` | string | yes |  |  |
| `username` | string | yes |  |  |

**Reply 200**: Success

[`SignIn`](#signin).

### POST /api/login/two-factor

Finish a sign-in with a code

|  |  |
|---|---|
| Who may call | anyone |
| Errors | 400, 403, 429, 503 |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `challenge` | string | yes |  |  |
| `code` | string | yes |  |  |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `ok` | boolean | yes |  |  |

### POST /api/view

Open a view link

Opens the account a view link shows, read-only, in this browser. Any session the browser held ends first. A view never asks for a two-factor code: it can change nothing. With auto, a link made without auto_open answers 409 and spends nothing.

|  |  |
|---|---|
| Who may call | anyone |
| Errors | 400, 403, 409, 429, 503 |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `auto` | boolean | no |  |  |
| `credential` | string | yes |  |  |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `ok` | boolean | yes |  |  |

## API keys

| Method | Path | Summary | Who may call |
|---|---|---|---|
| GET | [`/api/admin/keys`](#get-apiadminkeys) | Every key in the app | browser session only, admins |
| POST | [`/api/admin/keys`](#post-apiadminkeys) | Create a key that acts as someone else | browser session only, admins |
| POST | [`/api/admin/keys/{key_id}/delete`](#post-apiadminkeyskey_iddelete) | Delete anyone's key | browser session only, admins |
| POST | [`/api/admin/keys/{key_id}/expiry`](#post-apiadminkeyskey_idexpiry) | Change when anyone's key expires | browser session only, admins |
| POST | [`/api/admin/keys/{key_id}/rename`](#post-apiadminkeyskey_idrename) | Rename anyone's key | browser session only, admins |
| POST | [`/api/admin/keys/{key_id}/restore`](#post-apiadminkeyskey_idrestore) | Undo deleting anyone's key | browser session only, admins |
| POST | [`/api/admin/keys/{key_id}/revoke`](#post-apiadminkeyskey_idrevoke) | Revoke anyone's key | browser session or API key, admins |
| GET | [`/api/admin/users/{user_id}/keys`](#get-apiadminusersuser_idkeys) | An account's keys | browser session or API key, admins |
| POST | [`/api/admin/users/{user_id}/keys`](#post-apiadminusersuser_idkeys) | Make a key for an account | browser session or API key, admins |
| GET | [`/api/keys`](#get-apikeys) | Your API keys | browser session only, anyone signed in |
| POST | [`/api/keys`](#post-apikeys) | Create an API key | browser session only, anyone signed in |
| POST | [`/api/keys/self/mint`](#post-apikeysselfmint) | Make a short-lived key for an agent | API key only, anyone signed in |
| POST | [`/api/keys/self/revoke`](#post-apikeysselfrevoke) | Revoke the calling key | API key only, anyone signed in |
| POST | [`/api/keys/self/rotate`](#post-apikeysselfrotate) | Rotate the calling key | API key only, anyone signed in |
| POST | [`/api/keys/{key_id}/delete`](#post-apikeyskey_iddelete) | Delete one of your keys | browser session only, anyone signed in |
| POST | [`/api/keys/{key_id}/expiry`](#post-apikeyskey_idexpiry) | Change when one of your keys expires | browser session only, anyone signed in |
| POST | [`/api/keys/{key_id}/mint-keys`](#post-apikeyskey_idmint-keys) | Let one of your keys make keys | browser session only, anyone signed in |
| POST | [`/api/keys/{key_id}/rename`](#post-apikeyskey_idrename) | Rename one of your keys | browser session only, anyone signed in |
| POST | [`/api/keys/{key_id}/restore`](#post-apikeyskey_idrestore) | Undo deleting one of your keys | browser session only, anyone signed in |
| POST | [`/api/keys/{key_id}/revoke`](#post-apikeyskey_idrevoke) | Revoke one of your keys | browser session only, anyone signed in |
| POST | [`/api/keys/{key_id}/rotate`](#post-apikeyskey_idrotate) | Rotate one of your keys | browser session only, anyone signed in |
| POST | [`/api/keys/{key_id}/sign-in`](#post-apikeyskey_idsign-in) | Let one of your keys make sign-in links | browser session only, anyone signed in |

### GET /api/admin/keys

Every key in the app

|  |  |
|---|---|
| Who may call | browser session only, admins |
| Errors | 400, 401, 403, 404, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `limit` | query | integer | no | 1 to 1000; default `200` | Rows to return. Default 200. |
| `offset` | query | integer | no | at least 0 | Rows to skip: the next value of the previous page. |
| `q` | query | string | no |  | Keep keys whose name or owner contains this, in any case. |
| `live` | query | string | no | one of `true` | Leave out revoked and expired keys. |
| `sort` | query | string | no | one of `display_name`, `name`, `role`, `last_used_at`, `expires_at`, `created_at` | Field to sort the whole list by. Rows without it go last. |
| `dir` | query | string | no | one of `asc`, `desc` | Default asc. |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `keys` | array of [`APIKey`](#apikey) | yes |  |  |
| `next` | integer or null | yes |  | Offset of the next page, or null on the last one. |
| `total` | integer | yes |  |  |

### POST /api/admin/keys

Create a key that acts as someone else

Any admin may do this for an ordinary user, and only the owner for another admin. Nobody may do it for the owner. The key records who made it and shows that to the person it acts as.

|  |  |
|---|---|
| Who may call | browser session only, admins |
| Errors | 400, 401, 403, 404, 429, 503 |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |
| `expires_in_days` | integer or null | no | 0 to 3650 | Absent or null: the configured default. 0: never expires. |
| `name` | string | yes | 1 to 80 characters |  |
| `role` | string | no | one of `admin`, `user`, `viewer`; default `user` |  |
| `user_id` | integer | yes | at least 1 |  |

**Reply 201**: Success

[`NewAPIKey`](#newapikey).

### POST /api/admin/keys/{key_id}/delete

Delete anyone's key

|  |  |
|---|---|
| Who may call | browser session only, admins |
| Errors | 400, 401, 403, 404, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `key_id` | path | string | yes |  | The key's id, from GET /api/keys (GET /api/admin/keys for anyone's). |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `ok` | boolean | yes |  |  |

### POST /api/admin/keys/{key_id}/expiry

Change when anyone's key expires

|  |  |
|---|---|
| Who may call | browser session only, admins |
| Errors | 400, 401, 403, 404, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `key_id` | path | string | yes |  | The key's id, from GET /api/keys (GET /api/admin/keys for anyone's). |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |
| `expires_in_days` | integer | yes | 0 to 3650 | Counted from now. 0 means it never expires. |

**Reply 200**: Success

[`APIKey`](#apikey).

### POST /api/admin/keys/{key_id}/rename

Rename anyone's key

|  |  |
|---|---|
| Who may call | browser session only, admins |
| Errors | 400, 401, 403, 404, 409, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `key_id` | path | string | yes |  | The key's id, from GET /api/keys (GET /api/admin/keys for anyone's). |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |
| `expect` | string or null | no |  | The name you think it has. Answers 409 if it has another. |
| `name` | string | yes | 1 to 80 characters | 1-80 characters. |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `name` | string | yes |  |  |
| `ok` | boolean | yes |  |  |

### POST /api/admin/keys/{key_id}/restore

Undo deleting anyone's key

|  |  |
|---|---|
| Who may call | browser session only, admins |
| Errors | 400, 401, 403, 404, 409, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `key_id` | path | string | yes |  | The key's id, from GET /api/keys (GET /api/admin/keys for anyone's). |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |

**Reply 200**: Success

[`APIKey`](#apikey).

### POST /api/admin/keys/{key_id}/revoke

Revoke anyone's key

Stops the key at once, and every key it made, down the chain. Needs a browser session or a key with may_mint_keys (any other key gets 403 key_minting_off), which may not revoke the owner's keys.

|  |  |
|---|---|
| Who may call | browser session or API key, admins |
| MCP tool | None, HTTP only: Manages API keys, which no MCP tool does. |
| Errors | 400, 401, 403, 404, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `key_id` | path | string | yes |  | The key's id, from GET /api/keys (GET /api/admin/keys for anyone's). |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `ok` | boolean | yes |  |  |

### GET /api/admin/users/{user_id}/keys

An account's keys

One account's keys, revoked and expired ones included, newest first. Each row says which key minted it (minted_by_key, empty when a person made it). Needs a browser session or a key with may_mint_keys; any other key gets 403 key_minting_off. Follows the owner ladder: nobody lists the owner's keys this way, and only the owner lists another admin's.

|  |  |
|---|---|
| Who may call | browser session or API key, admins |
| MCP tool | None, HTTP only: Manages API keys, which no MCP tool does. |
| Errors | 400, 401, 403, 404, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `user_id` | path | integer | yes | at least 1 | The account's id, from GET /api/admin/users (admin_list_users over MCP). |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `keys` | array of [`APIKey`](#apikey) | yes |  |  |

### POST /api/admin/users/{user_id}/keys

Make a key for an account

Needs a browser session or a key the owner allowed to make keys (may_mint_keys); any other key gets 403 key_minting_off. The role is capped at the account's own; expires_in_days is required (1-365). Never for the owner. The new key records the key that made it, can never make keys or sign-in links itself, and is revoked when that key is revoked or deleted. Answers with the key and its credential, shown only now.

|  |  |
|---|---|
| Who may call | browser session or API key, admins |
| MCP tool | None, HTTP only: Makes an API key, which no MCP tool does. |
| Errors | 400, 401, 403, 404, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `user_id` | path | integer | yes | at least 1 | The account's id, from GET /api/admin/users (admin_list_users over MCP). |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |
| `expires_in_days` | integer | yes | 1 to 365 | Required: 1-365. A minted key always expires. |
| `name` | string | yes | 1 to 80 characters |  |
| `role` | string | yes | one of `admin`, `user`, `viewer` | Capped at the account's own role. |

**Reply 201**: Success

[`NewAPIKey`](#newapikey).

### GET /api/keys

Your API keys

|  |  |
|---|---|
| Who may call | browser session only, anyone signed in |
| Errors | 400, 401, 403, 404, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `limit` | query | integer | no | 1 to 1000; default `200` | Rows to return. Default 200. |
| `offset` | query | integer | no | at least 0 | Rows to skip: the next value of the previous page. |
| `q` | query | string | no |  | Keep keys whose name contains this, in any case. |
| `live` | query | string | no | one of `true` | Leave out revoked and expired keys. |
| `sort` | query | string | no | one of `name`, `role`, `last_used_at`, `expires_at`, `created_at` | Field to sort the whole list by. Rows without it go last. |
| `dir` | query | string | no | one of `asc`, `desc` | Default asc. |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `keys` | array of [`APIKey`](#apikey) | yes |  |  |
| `next` | integer or null | yes |  | Offset of the next page, or null on the last one. |
| `total` | integer | yes |  |  |

### POST /api/keys

Create an API key

|  |  |
|---|---|
| Who may call | browser session only, anyone signed in |
| Errors | 400, 401, 403, 404, 429, 503 |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |
| `expires_in_days` | integer or null | no | 0 to 3650 | Absent or null: the configured default. 0: never expires. |
| `name` | string | yes | 1 to 80 characters |  |
| `role` | string | no | one of `admin`, `user`, `viewer`; default `user` |  |

**Reply 201**: Success

[`NewAPIKey`](#newapikey).

### POST /api/keys/self/mint

Make a short-lived key for an agent

Makes an agent key: acts as the same account as the calling key, an hour by default (expires_in_minutes, 1-1440, never past the calling key's expiry), with the calling key's role or a lower one. Use it to call this HTTP API directly, with Authorization: Bearer <credential>, for bulk work, large data or a route that has no MCP tool. It is revoked with the calling key, cannot make agent keys itself, and a key holds at most 5 live ones. Answers the key and its credential (shown only now), the server's base_url, the API reference's address and the address that revokes it.

|  |  |
|---|---|
| Who may call | API key only, anyone signed in |
| MCP tool | [`mint_api_key`](mcp.md#mint_api_key) |
| Errors | 400, 401, 403, 404, 429, 503 |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |
| `expires_in_minutes` | integer or null | no | 1 to 1440 | 1-1440 (24 hours). Default 60. Never later than the calling key's own expiry. |
| `name` | string | no | at most 80 characters | A label for the key list. Default: Agent key. |
| `role` | string | no | one of `admin`, `user`, `viewer` | Default: the calling key's role. May be lower, never higher. |

**Reply 201**: Success

[`AgentKey`](#agentkey).

### POST /api/keys/self/revoke

Revoke the calling key

Revokes the calling key at once, with the keys, login links and invite links it made. A viewer key may call it.

|  |  |
|---|---|
| Who may call | API key only, anyone signed in |
| MCP tool | None, HTTP only: Revokes the calling key: over MCP it would end the connection's own key. |
| Errors | 400, 401, 403, 404, 429, 503 |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `ok` | boolean | yes |  |  |

### POST /api/keys/self/rotate

Rotate the calling key

Gives the calling key a new secret and answers its new credential, shown only now. The old secret stops working at once. The key's id, name, role, grants, lineage and expiry stay as they are, so the keys and links it made keep working; rotating never extends the expiry. A viewer key may call it.

|  |  |
|---|---|
| Who may call | API key only, anyone signed in |
| MCP tool | None, HTTP only: Makes an API key's credential, which no MCP tool does. |
| Errors | 400, 401, 403, 404, 429, 503 |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |

**Reply 200**: Success

[`RotatedKey`](#rotatedkey).

### POST /api/keys/{key_id}/delete

Delete one of your keys

|  |  |
|---|---|
| Who may call | browser session only, anyone signed in |
| Errors | 400, 401, 403, 404, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `key_id` | path | string | yes |  | The key's id, from GET /api/keys (GET /api/admin/keys for anyone's). |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `ok` | boolean | yes |  |  |

### POST /api/keys/{key_id}/expiry

Change when one of your keys expires

|  |  |
|---|---|
| Who may call | browser session only, anyone signed in |
| Errors | 400, 401, 403, 404, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `key_id` | path | string | yes |  | The key's id, from GET /api/keys (GET /api/admin/keys for anyone's). |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |
| `expires_in_days` | integer | yes | 0 to 3650 | Counted from now. 0 means it never expires. |

**Reply 200**: Success

[`APIKey`](#apikey).

### POST /api/keys/{key_id}/mint-keys

Let one of your keys make keys

The owner or an instance admin, on one of your own admin-role keys. When on, the key may make keys for other accounts (never the owner's) through POST /api/admin/users/{user_id}/keys, list them, and revoke them. Each key it makes records it, and revoking or deleting this key revokes them all.

|  |  |
|---|---|
| Who may call | browser session only, anyone signed in |
| Errors | 400, 401, 403, 404, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `key_id` | path | string | yes |  | The key's id, from GET /api/keys (GET /api/admin/keys for anyone's). |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |
| `may_mint_keys` | boolean | yes |  | true lets this key make, list and revoke other accounts' keys, each recording this key and revoked with it. |

**Reply 200**: Success

[`APIKey`](#apikey).

### POST /api/keys/{key_id}/rename

Rename one of your keys

|  |  |
|---|---|
| Who may call | browser session only, anyone signed in |
| Errors | 400, 401, 403, 404, 409, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `key_id` | path | string | yes |  | The key's id, from GET /api/keys (GET /api/admin/keys for anyone's). |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |
| `expect` | string or null | no |  | The name you think it has. Answers 409 if it has another. |
| `name` | string | yes | 1 to 80 characters | 1-80 characters. |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `name` | string | yes |  |  |
| `ok` | boolean | yes |  |  |

### POST /api/keys/{key_id}/restore

Undo deleting one of your keys

|  |  |
|---|---|
| Who may call | browser session only, anyone signed in |
| Errors | 400, 401, 403, 404, 409, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `key_id` | path | string | yes |  | The key's id, from GET /api/keys (GET /api/admin/keys for anyone's). |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |

**Reply 200**: Success

[`APIKey`](#apikey).

### POST /api/keys/{key_id}/revoke

Revoke one of your keys

|  |  |
|---|---|
| Who may call | browser session only, anyone signed in |
| Errors | 400, 401, 403, 404, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `key_id` | path | string | yes |  | The key's id, from GET /api/keys (GET /api/admin/keys for anyone's). |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `ok` | boolean | yes |  |  |

### POST /api/keys/{key_id}/rotate

Rotate one of your keys

The owner only: gives one of the owner's own keys a new secret and answers its new credential, shown only now. The old secret stops working at once; nothing else about the key changes.

|  |  |
|---|---|
| Who may call | browser session only, anyone signed in |
| Errors | 400, 401, 403, 404, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `key_id` | path | string | yes |  | The key's id, from GET /api/keys (GET /api/admin/keys for anyone's). |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |

**Reply 200**: Success

[`RotatedKey`](#rotatedkey).

### POST /api/keys/{key_id}/sign-in

Let one of your keys make sign-in links

Off by default. When on, the key may ask POST /api/account/login-link for a link that signs your account in on a browser, which then can do everything you can, including what keys may not. The link works once, for at most 15 minutes.

|  |  |
|---|---|
| Who may call | browser session only, anyone signed in |
| Errors | 400, 401, 403, 404, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `key_id` | path | string | yes |  | The key's id, from GET /api/keys (GET /api/admin/keys for anyone's). |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |
| `may_sign_in` | boolean | yes |  | true lets the key make a login link for your account: one that works once, for at most 15 minutes. |

**Reply 200**: Success

[`APIKey`](#apikey).

## Files

| Method | Path | Summary | Who may call |
|---|---|---|---|
| GET | [`/api/account/storage`](#get-apiaccountstorage) | Your storage | browser session or API key, anyone signed in |
| GET | [`/api/admin/files`](#get-apiadminfiles) | List everyone's files | browser session or API key, admins |
| POST | [`/api/admin/files/{file_id}/delete`](#post-apiadminfilesfile_iddelete) | Delete anyone's file | browser session only, admins |
| GET | [`/api/admin/files/{file_id}/download`](#get-apiadminfilesfile_iddownload) | Download anyone's file | browser session only, admins |
| POST | [`/api/admin/files/{file_id}/rename`](#post-apiadminfilesfile_idrename) | Rename any file | browser session only, admins |
| POST | [`/api/admin/files/{file_id}/restore`](#post-apiadminfilesfile_idrestore) | Put back a deleted file | browser session only, admins |
| GET | [`/api/admin/storage`](#get-apiadminstorage) | Storage for everyone | browser session or API key, admins |
| POST | [`/api/bulk/files/delete`](#post-apibulkfilesdelete) | Delete a file, for many at once | browser session or API key, anyone signed in |
| POST | [`/api/bulk/files/restore`](#post-apibulkfilesrestore) | Restore a deleted file, for many at once | browser session or API key, anyone signed in |
| GET | [`/api/files`](#get-apifiles) | List your files | browser session or API key, anyone signed in |
| POST | [`/api/files`](#post-apifiles) | Start an upload | browser session or API key, anyone signed in |
| GET | [`/api/files/{file_id}`](#get-apifilesfile_id) | One of your files | browser session or API key, anyone signed in |
| POST | [`/api/files/{file_id}/chunks/{index}`](#post-apifilesfile_idchunksindex) | Send the next piece of an upload | browser session or API key, anyone signed in |
| POST | [`/api/files/{file_id}/delete`](#post-apifilesfile_iddelete) | Delete a file | browser session or API key, anyone signed in |
| GET | [`/api/files/{file_id}/download`](#get-apifilesfile_iddownload) | Download one of your files | browser session or API key, anyone signed in |
| POST | [`/api/files/{file_id}/finish`](#post-apifilesfile_idfinish) | Finish an upload | browser session or API key, anyone signed in |
| POST | [`/api/files/{file_id}/rename`](#post-apifilesfile_idrename) | Rename a file | browser session or API key, anyone signed in |
| POST | [`/api/files/{file_id}/restore`](#post-apifilesfile_idrestore) | Restore a deleted file | browser session or API key, anyone signed in |

### GET /api/account/storage

Your storage

How many bytes your files use, and your quota (files.quota_bytes_per_user, always above 0).

|  |  |
|---|---|
| Who may call | browser session or API key, anyone signed in |
| MCP tool | [`my_storage`](mcp.md#my_storage) |
| Errors | 401, 404, 429, 503 |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `quota_bytes` | integer | yes |  |  |
| `used_bytes` | integer | yes |  |  |

### GET /api/admin/files

List everyone's files

Every account's files, a page at a time, with whose each one is (user_id, user_name). next is the offset of the following page, or null on the last one.

|  |  |
|---|---|
| Who may call | browser session or API key, admins |
| MCP tool | [`admin_list_files`](mcp.md#admin_list_files) |
| Errors | 400, 401, 403, 404, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `limit` | query | integer | no | 1 to 1000; default `200` | Rows to return. Default 200. |
| `offset` | query | integer | no | at least 0 | Rows to skip: the next value of the previous page. |
| `q` | query | string | no |  | Keep files whose name or owner contains this, in any case. |
| `sort` | query | string | no | one of `name`, `user_name`, `size`, `created_at` | Field to sort the whole list by. Rows without it go last. |
| `dir` | query | string | no | one of `asc`, `desc` | Default asc. |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `files` | array of object | yes |  |  |
| `files[].chunks` | integer | yes |  |  |
| `files[].created_at` | string (date-time) | yes |  |  |
| `files[].id` | string | yes |  |  |
| `files[].name` | string | yes |  |  |
| `files[].received` | integer | yes |  |  |
| `files[].size` | integer | yes |  |  |
| `files[].state` | string | yes | one of `uploading`, `ready` |  |
| `files[].type` | string | yes |  |  |
| `files[].user_id` | integer | yes |  |  |
| `files[].user_name` | string | yes |  |  |
| `next` | integer or null | yes |  | Offset of the next page, or null on the last one. |
| `total` | integer | yes |  |  |

### POST /api/admin/files/{file_id}/delete

Delete anyone's file

|  |  |
|---|---|
| Who may call | browser session only, admins |
| Errors | 400, 401, 403, 404, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `file_id` | path | string | yes |  | The file's id, from GET /api/admin/files (admin_list_files over MCP). |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `ok` | boolean | yes |  |  |

### GET /api/admin/files/{file_id}/download

Download anyone's file

Written to the activity log when the file is someone else's.

|  |  |
|---|---|
| Who may call | browser session only, admins |
| Errors | 400, 401, 403, 404, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `file_id` | path | string | yes |  | The file's id, from GET /api/admin/files (admin_list_files over MCP). |

**Reply 200**: The file, always as an attachment

Raw bytes, as `application/octet-stream`.

### POST /api/admin/files/{file_id}/rename

Rename any file

|  |  |
|---|---|
| Who may call | browser session only, admins |
| Errors | 400, 401, 403, 404, 409, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `file_id` | path | string | yes |  | The file's id, from GET /api/admin/files (admin_list_files over MCP). |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |
| `expect` | string or null | no |  | The name you think it has. Answers 409 if it has another. |
| `name` | string | yes |  | Cleaned like an upload's name. 1-255 bytes. |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `name` | string | yes |  | As stored. |
| `ok` | boolean | yes |  |  |

### POST /api/admin/files/{file_id}/restore

Put back a deleted file

|  |  |
|---|---|
| Who may call | browser session only, admins |
| Errors | 400, 401, 403, 404, 409, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `file_id` | path | string | yes |  | The file's id, from GET /api/admin/files (admin_list_files over MCP). |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |

**Reply 200**: Success

[`File`](#file).

### GET /api/admin/storage

Storage for everyone

How many bytes everyone's files use together, and this instance's storage limit (0 for none).

|  |  |
|---|---|
| Who may call | browser session or API key, admins |
| MCP tool | [`admin_storage`](mcp.md#admin_storage) |
| Errors | 401, 403, 404, 429, 503 |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `quota_bytes` | integer | yes |  | The instance's storage limit, or 0 for none. |
| `used_bytes` | integer | yes |  |  |

### POST /api/bulk/files/delete

Delete a file, for many at once

Runs POST /api/files/{file_id}/delete once per item: items holds each one's id and fields, shared the fields they have in common (an item's own win). Each runs as that route would, in order, and one failing does not stop the rest; the reply says how each went. At most 100 items.

|  |  |
|---|---|
| Who may call | browser session or API key, anyone signed in |
| MCP tool | [`files_delete_bulk`](mcp.md#files_delete_bulk) |
| Errors | 400, 401, 403, 404, 429, 503 |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |
| `items` | array of object | yes |  | One entry per thing to change: its id, and any field that differs from shared. |
| `items[].file_id` | string | yes |  | The file's id, from GET /api/files (files_list over MCP). |
| `shared` | object | no |  | Fields every item gets, unless the item sets its own. |

**Reply 200**: Success

[`BulkReply`](#bulkreply).

### POST /api/bulk/files/restore

Restore a deleted file, for many at once

Runs POST /api/files/{file_id}/restore once per item: items holds each one's id and fields, shared the fields they have in common (an item's own win). Each runs as that route would, in order, and one failing does not stop the rest; the reply says how each went. At most 100 items.

|  |  |
|---|---|
| Who may call | browser session or API key, anyone signed in |
| MCP tool | [`files_restore_bulk`](mcp.md#files_restore_bulk) |
| Errors | 400, 401, 403, 404, 429, 503 |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |
| `items` | array of object | yes |  | One entry per thing to change: its id, and any field that differs from shared. |
| `items[].file_id` | string | yes |  | The file's id, from GET /api/files (files_list over MCP). |
| `shared` | object | no |  | Fields every item gets, unless the item sets its own. |

**Reply 200**: Success

[`BulkReply`](#bulkreply).

### GET /api/files

List your files

Your uploaded files, a page at a time: id, name, type, size, state (always ready: a file still uploading is not listed) and when. next is the offset of the following page, or null on the last one.

|  |  |
|---|---|
| Who may call | browser session or API key, anyone signed in |
| MCP tool | [`files_list`](mcp.md#files_list) |
| Errors | 400, 401, 404, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `limit` | query | integer | no | 1 to 1000; default `200` | Rows to return. Default 200. |
| `offset` | query | integer | no | at least 0 | Rows to skip: the next value of the previous page. |
| `q` | query | string | no |  | Keep files whose name contains this, in any case. |
| `sort` | query | string | no | one of `name`, `size`, `created_at` | Field to sort the whole list by. Rows without it go last. |
| `dir` | query | string | no | one of `asc`, `desc` | Default asc. |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `files` | array of [`File`](#file) | yes |  |  |
| `next` | integer or null | yes |  | Offset of the next page, or null on the last one. |
| `total` | integer | yes |  |  |

### POST /api/files

Start an upload

Then send each piece in order and finish. A file over files.max_file_bytes, or one that would pass files.quota_bytes_per_user, is a 409.

|  |  |
|---|---|
| Who may call | browser session or API key, anyone signed in |
| MCP tool | [`files_start_upload`](mcp.md#files_start_upload) |
| Errors | 400, 401, 403, 404, 409, 413, 429, 503 |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |
| `name` | string | yes |  |  |
| `size` | integer | yes | at least 0 |  |
| `type` | string | no |  | Shown in the list. Downloads are always application/octet-stream. |

**Reply 201**: Created

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `chunk_bytes` | integer | yes |  | Every piece but the last is exactly this long. |
| `chunks` | integer | yes |  |  |
| `created_at` | string (date-time) | yes |  |  |
| `id` | string | yes |  |  |
| `name` | string | yes |  |  |
| `received` | integer | yes |  |  |
| `size` | integer | yes |  |  |
| `state` | string | yes | one of `uploading`, `ready` |  |
| `type` | string | yes |  |  |

### GET /api/files/{file_id}

One of your files

One file: its details, and for an unfinished upload how many pieces have arrived (received), which is where to resume.

|  |  |
|---|---|
| Who may call | browser session or API key, anyone signed in |
| MCP tool | [`files_get`](mcp.md#files_get) |
| Errors | 400, 401, 404, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `file_id` | path | string | yes |  | The file's id, from GET /api/files (files_list over MCP). |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `chunk_bytes` | integer | yes |  | Every piece but the last is exactly this long. |
| `chunks` | integer | yes |  |  |
| `created_at` | string (date-time) | yes |  |  |
| `id` | string | yes |  |  |
| `name` | string | yes |  |  |
| `received` | integer | yes |  |  |
| `size` | integer | yes |  |  |
| `state` | string | yes | one of `uploading`, `ready` |  |
| `type` | string | yes |  |  |

### POST /api/files/{file_id}/chunks/{index}

Send the next piece of an upload

The body is the raw bytes. Pieces go in order, from 0. A browser session sends its csrf token in the X-CSRF-Token header. A 409 carries received, the piece to send next. Counts against server.rate_limit_upload_max.

|  |  |
|---|---|
| Who may call | browser session or API key, anyone signed in |
| MCP tool | None, HTTP only: File bytes: MCP messages are JSON, and clients cap their size. files_start_upload says where to send each piece, with the same key. |
| Errors | 400, 401, 403, 404, 409, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `file_id` | path | string | yes |  | The file's id, from GET /api/files (files_list over MCP). |
| `index` | path | integer | yes | at least 0 |  |
| `X-CSRF-Token` | header | string | no |  | From GET /api/me. Browser sessions only. |

**Request body**

Raw bytes, as `application/octet-stream`.

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `received` | integer | yes |  |  |

### POST /api/files/{file_id}/delete

Delete a file

Move one of your files to the bin. It can be restored for ten minutes; after that it is gone.

|  |  |
|---|---|
| Who may call | browser session or API key, anyone signed in |
| MCP tool | [`files_delete`](mcp.md#files_delete) |
| Errors | 400, 401, 403, 404, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `file_id` | path | string | yes |  | The file's id, from GET /api/files (files_list over MCP). |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `ok` | boolean | yes |  |  |

### GET /api/files/{file_id}/download

Download one of your files

|  |  |
|---|---|
| Who may call | browser session or API key, anyone signed in |
| MCP tool | [`files_download_url`](mcp.md#files_download_url) |
| Errors | 400, 401, 404, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `file_id` | path | string | yes |  | The file's id, from GET /api/files (files_list over MCP). |

**Reply 200**: The file, always as an attachment

Raw bytes, as `application/octet-stream`.

### POST /api/files/{file_id}/finish

Finish an upload

Seal an upload once every piece has arrived; the file is then ready to download. Asked again, it answers the same. If pieces are missing it says how many arrived (received).

|  |  |
|---|---|
| Who may call | browser session or API key, anyone signed in |
| MCP tool | [`files_finish_upload`](mcp.md#files_finish_upload) |
| Errors | 400, 401, 403, 404, 409, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `file_id` | path | string | yes |  | The file's id, from GET /api/files (files_list over MCP). |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |

**Reply 200**: Success

[`File`](#file).

### POST /api/files/{file_id}/rename

Rename a file

Give one of your files a new name. expect, when given, is the name you think it has now; a rename made meanwhile is refused with the current name.

|  |  |
|---|---|
| Who may call | browser session or API key, anyone signed in |
| MCP tool | [`files_rename`](mcp.md#files_rename) |
| Errors | 400, 401, 403, 404, 409, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `file_id` | path | string | yes |  | The file's id, from GET /api/files (files_list over MCP). |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |
| `expect` | string or null | no |  | The name you think it has. Answers 409 if it has another. |
| `name` | string | yes |  | Cleaned like an upload's name. 1-255 bytes. |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `name` | string | yes |  | As stored. |
| `ok` | boolean | yes |  |  |

### POST /api/files/{file_id}/restore

Restore a deleted file

Bring back a file you deleted, while it is still in the bin and your storage quota has room.

|  |  |
|---|---|
| Who may call | browser session or API key, anyone signed in |
| MCP tool | [`files_restore`](mcp.md#files_restore) |
| Errors | 400, 401, 403, 404, 409, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `file_id` | path | string | yes |  | The file's id, from GET /api/files (files_list over MCP). |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |

**Reply 200**: Success

[`File`](#file).

## Admin

| Method | Path | Summary | Who may call |
|---|---|---|---|
| GET | [`/api/admin/mirrors`](#get-apiadminmirrors) | Mirrors between accounts | browser session or API key, admins |
| POST | [`/api/admin/mirrors`](#post-apiadminmirrors) | Mirror one account's data into another | browser session or API key, admins |
| POST | [`/api/admin/mirrors/{mirror_id}/delete`](#post-apiadminmirrorsmirror_iddelete) | End a mirror | browser session or API key, admins |
| POST | [`/api/admin/mirrors/{mirror_id}/sync`](#post-apiadminmirrorsmirror_idsync) | Bring a mirror up to date now | browser session or API key, admins |
| GET | [`/api/admin/theme-defaults`](#get-apiadmintheme-defaults) | Default themes | browser session or API key, admins |
| POST | [`/api/admin/theme-defaults`](#post-apiadmintheme-defaults) | Replace the default themes | browser session or API key, admins |
| GET | [`/api/admin/users`](#get-apiadminusers) | List users | browser session or API key, admins |
| POST | [`/api/admin/users`](#post-apiadminusers) | Create an account | browser session or API key, admins |
| POST | [`/api/admin/users/{user_id}/cancel-login-link`](#post-apiadminusersuser_idcancel-login-link) | Stop an account's login link working | browser session or API key, admins |
| POST | [`/api/admin/users/{user_id}/copy-from`](#post-apiadminusersuser_idcopy-from) | Copy another account's data into this one | browser session or API key, admins |
| POST | [`/api/admin/users/{user_id}/delete`](#post-apiadminusersuser_iddelete) | Delete an account | browser session or API key, admins |
| POST | [`/api/admin/users/{user_id}/disabled`](#post-apiadminusersuser_iddisabled) | Disable or enable a user | browser session or API key, admins |
| POST | [`/api/admin/users/{user_id}/expiry`](#post-apiadminusersuser_idexpiry) | Set when an account expires | browser session or API key, admins |
| POST | [`/api/admin/users/{user_id}/export`](#post-apiadminusersuser_idexport) | Export an account's data to move it | browser session or API key, admins |
| POST | [`/api/admin/users/{user_id}/import`](#post-apiadminusersuser_idimport) | Import an account's data from another instance | browser session or API key, admins |
| POST | [`/api/admin/users/{user_id}/reissue-login`](#post-apiadminusersuser_idreissue-login) | A new login link for an account | browser session or API key, admins |
| POST | [`/api/admin/users/{user_id}/rename`](#post-apiadminusersuser_idrename) | Rename someone | browser session or API key, admins |
| POST | [`/api/admin/users/{user_id}/reset-two-factor`](#post-apiadminusersuser_idreset-two-factor) | Turn off an account's two-factor | browser session or API key, admins |
| POST | [`/api/admin/users/{user_id}/revoke-access`](#post-apiadminusersuser_idrevoke-access) | Revoke a user's access | browser session or API key, admins |
| POST | [`/api/admin/users/{user_id}/role`](#post-apiadminusersuser_idrole) | Change an account's role | browser session or API key, admins |
| GET | [`/api/admin/users/{user_id}/sessions`](#get-apiadminusersuser_idsessions) | An account's signed-in devices | browser session or API key, admins |
| POST | [`/api/admin/users/{user_id}/sessions/{session_id}/revoke`](#post-apiadminusersuser_idsessionssession_idrevoke) | Sign out one of an account's devices | browser session or API key, admins |
| POST | [`/api/admin/users/{user_id}/theme`](#post-apiadminusersuser_idtheme) | Give an account a theme | browser session or API key, admins |
| GET | [`/api/admin/users/{user_id}/view-links`](#get-apiadminusersuser_idview-links) | An account's view links | browser session or API key, admins |
| POST | [`/api/admin/users/{user_id}/view-links`](#post-apiadminusersuser_idview-links) | Make a view link to an account | browser session or API key, admins |
| POST | [`/api/admin/users/{user_id}/view-links/{link_id}/revoke`](#post-apiadminusersuser_idview-linkslink_idrevoke) | Stop an account's view link | browser session or API key, admins |
| POST | [`/api/bulk/admin/users/cancel-login-link`](#post-apibulkadminuserscancel-login-link) | Stop an account's login link working, for many at once | browser session or API key, admins |
| POST | [`/api/bulk/admin/users/delete`](#post-apibulkadminusersdelete) | Delete an account, for many at once | browser session or API key, admins |
| POST | [`/api/bulk/admin/users/disabled`](#post-apibulkadminusersdisabled) | Disable or enable a user, for many at once | browser session or API key, admins |
| POST | [`/api/bulk/admin/users/reset-two-factor`](#post-apibulkadminusersreset-two-factor) | Turn off an account's two-factor, for many at once | browser session or API key, admins |
| POST | [`/api/bulk/admin/users/revoke-access`](#post-apibulkadminusersrevoke-access) | Revoke a user's access, for many at once | browser session or API key, admins |
| POST | [`/api/bulk/admin/users/role`](#post-apibulkadminusersrole) | Change an account's role, for many at once | browser session or API key, admins |
| POST | [`/api/bulk/admin/users/sessions/revoke`](#post-apibulkadminuserssessionsrevoke) | Sign out one of an account's devices, for many at once | browser session or API key, admins |

### GET /api/admin/mirrors

Mirrors between accounts

Every mirror, or with user_id only those that account is on, with each one's last sync, its report and any error.

|  |  |
|---|---|
| Who may call | browser session or API key, admins |
| MCP tool | [`admin_list_mirrors`](mcp.md#admin_list_mirrors) |
| Errors | 400, 401, 403, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `user_id` | query | integer | no | at least 0 | Only the mirrors this account is on, either side. |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `mirrors` | array of [`Mirror`](#mirror) | yes |  |  |

### POST /api/admin/mirrors

Mirror one account's data into another

Copies what from_user_id makes in the app to to_user_id, and keeps the copies current: new records, changes and deletes follow within about a minute. two_way mirrors to_user_id's back as well; when a record changed on both sides, the later change wins. Records that arrived through a mirror are never mirrored onward. The parts are copy-from's (themes and shortcuts are not mirrored); the refusals are copy-from's, plus 409 when the two accounts already have a mirror. The first sync runs now, and the reply carries its report. With settings it mirrors the two accounts' settings and no records; two accounts may have one mirror of each kind.

|  |  |
|---|---|
| Who may call | browser session or API key, admins |
| MCP tool | [`admin_create_mirror`](mcp.md#admin_create_mirror) |
| Errors | 400, 401, 403, 404, 409, 429, 503 |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |
| `from_user_id` | integer | yes | at least 1 | The account whose data is mirrored. |
| `on_name_clash` | string | no | one of `suffix`, `merge`, `skip` | A record whose name the other account already has: suffix (the default) copies it with " (from <name>)" added; skip leaves it out. merge is suffix here. |
| `settings` | boolean | no |  | Mirror the settings instead of the records: the board, keyboard shortcuts, themes, notes for agents, yes or no play and live calls. to_user_id's own are replaced now, and each later change follows as it is saved. |
| `to_user_id` | integer | yes | at least 1 | The account that receives the copies. |
| `two_way` | boolean | no |  | Mirror to_user_id's data back to from_user_id too. When a record changed on both sides, the later change wins. |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `mirror` | [`Mirror`](#mirror) or null | yes |  |  |

### POST /api/admin/mirrors/{mirror_id}/delete

End a mirror

The mirror stops. Its copies stay, as ordinary records of the account they are in, unless remove_copies is true.

|  |  |
|---|---|
| Who may call | browser session or API key, admins |
| MCP tool | [`admin_delete_mirror`](mcp.md#admin_delete_mirror) |
| Errors | 400, 401, 403, 404, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `mirror_id` | path | integer | yes | at least 1 | The mirror's id, from GET /api/admin/mirrors (admin_list_mirrors over MCP). |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |
| `remove_copies` | boolean | no |  | Delete the copies the mirror made too. Without it they stay, as ordinary records of the account they are in. |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `ok` | boolean | yes |  |  |
| `removed` | integer | yes |  | Copies deleted (remove_copies). |

### POST /api/admin/mirrors/{mirror_id}/sync

Bring a mirror up to date now

Runs the mirror's sync now and answers with it; the sync also runs on its own every 30 seconds or so.

|  |  |
|---|---|
| Who may call | browser session or API key, admins |
| MCP tool | [`admin_sync_mirror`](mcp.md#admin_sync_mirror) |
| Errors | 400, 401, 403, 404, 409, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `mirror_id` | path | integer | yes | at least 1 | The mirror's id, from GET /api/admin/mirrors (admin_list_mirrors over MCP). |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `mirror` | [`Mirror`](#mirror) or null | yes |  |  |

### GET /api/admin/theme-defaults

Default themes

The theme list everyone without their own list sees. themes is null while the built-in ones apply.

|  |  |
|---|---|
| Who may call | browser session or API key, admins |
| MCP tool | [`admin_get_theme_defaults`](mcp.md#admin_get_theme_defaults) |
| Errors | 401, 403, 404, 429, 503 |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `builtins` | integer | yes |  | Which built-in themes that list has seen (see builtins on POST /api/account/themes). |
| `themes` | array of [`Theme`](#theme) or null | yes |  | null while the built-in themes apply. |

### POST /api/admin/theme-defaults

Replace the default themes

Replace the theme list everyone without their own list sees, 1 to 40 themes in the Theme schema of the API reference. null puts the built-in themes back.

|  |  |
|---|---|
| Who may call | browser session or API key, admins |
| MCP tool | [`admin_set_theme_defaults`](mcp.md#admin_set_theme_defaults) |
| Errors | 400, 401, 403, 404, 429, 503 |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `builtins` | integer | no |  | Which built-in themes this list has seen: the highest since in Theme.builtIn (static/js/theme.js) when it was saved. Built-in themes added after that join the list the browser shows. Left out: 0, the first ones. |
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |
| `themes` | array of [`Theme`](#theme) or null | no |  | 1 to 40 themes. null goes back to the built-in ones. |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `builtins` | integer | yes |  | Which built-in themes that list has seen (see builtins on POST /api/account/themes). |
| `ok` | boolean | yes |  |  |
| `themes` | array of [`Theme`](#theme) or null | yes |  |  |

### GET /api/admin/users

List users

Accounts, a page at a time, including disabled ones, with each one's role and which is the owner. next is the offset of the following page, or null on the last one.

|  |  |
|---|---|
| Who may call | browser session or API key, admins |
| MCP tool | [`admin_list_users`](mcp.md#admin_list_users) |
| Errors | 400, 401, 403, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `limit` | query | integer | no | 1 to 1000; default `200` | Rows to return. Default 200. |
| `offset` | query | integer | no | at least 0 | Rows to skip: the next value of the previous page. |
| `q` | query | string | no |  | Keep accounts whose name or username contains this, in any case. |
| `sort` | query | string | no | one of `display_name`, `role`, `disabled`, `created_at` | Field to sort the whole list by. Rows without it go last. |
| `dir` | query | string | no | one of `asc`, `desc` | Default asc. |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `next` | integer or null | yes |  | Offset of the next page, or null on the last one. |
| `total` | integer | yes |  |  |
| `users` | array of [`User`](#user) | yes |  |  |

### POST /api/admin/users

Create an account

Make a new account and its first login link, to hand to the person. role is admin, user or viewer (reads only). account_expires_at, when given, is when the account stops working. Answers with user_id and the link.

|  |  |
|---|---|
| Who may call | browser session or API key, admins |
| MCP tool | [`admin_create_user`](mcp.md#admin_create_user) |
| Errors | 400, 401, 403, 409, 429, 503 |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `account_expires_at` | string (date-time) or null | no |  | When the account stops working (RFC 3339). Left out: never. expires_in_minutes is the login link's expiry, not this. |
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |
| `display_name` | string | yes | 1 to 80 characters |  |
| `expires_in_minutes` | integer or null | no | 0 to 525600 | 0 never expires. Default auth.login_token_ttl_seconds for a link that works once, auth.multi_use_login_token_ttl_seconds otherwise. |
| `kind` | string | no | one of `person`, `service`; default `person` | person, the default. service is refused (403 service_account): a service account is made by Connect on the owner's API keys screen. |
| `max_uses` | integer or null | no | 0 to 1000 | Sign-ins the link allows: 1-1000, or 0 for unlimited. Default 1. |
| `role` | string | yes | one of `admin`, `user`, `viewer` |  |

**Reply 201**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `expires_at` | string (date-time) or null | yes |  | null when it never expires. |
| `expires_in_seconds` | integer | yes |  | 0 when it never expires. |
| `login_path` | string | yes |  | Path of the login link. A credential: treat it like a password. |
| `max_uses` | integer | yes |  | 0 when unlimited. |
| `unlimited` | boolean | yes |  |  |
| `user_id` | integer | yes |  |  |

### POST /api/admin/users/{user_id}/cancel-login-link

Stop an account's login link working

Void an account's live login link without making a new one: a link that went somewhere it should not have.

|  |  |
|---|---|
| Who may call | browser session or API key, admins |
| MCP tool | [`admin_cancel_login_link`](mcp.md#admin_cancel_login_link) |
| Errors | 400, 401, 403, 404, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `user_id` | path | integer | yes | at least 1 | The account's id, from GET /api/admin/users (admin_list_users over MCP). |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `ok` | boolean | yes |  |  |
| `removed` | integer | yes |  | Links removed: 0 or 1. |

### POST /api/admin/users/{user_id}/copy-from

Copy another account's data into this one

Copies what from_user_id made in the app (its themes and shortcuts, its files, and the app's own records) to user_id, as new records, in one step: all of it or none. Sessions, API keys, login and invite links, webhooks, the password, the PIN and two-factor are never copied. Themes and shortcuts are copied only to an account with none of its own. 409 when either account is the owner, an owner seat or a service account; the owner rule applies to both accounts. dry_run says what would be copied and writes nothing.

|  |  |
|---|---|
| Who may call | browser session or API key, admins |
| MCP tool | [`admin_copy_user_data`](mcp.md#admin_copy_user_data) |
| Errors | 400, 401, 403, 404, 409, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `user_id` | path | integer | yes | at least 1 | The account's id, from GET /api/admin/users (admin_list_users over MCP). |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |
| `dry_run` | boolean | no |  | Say what would be copied, and write nothing. |
| `from_user_id` | integer | yes | at least 1 | The account whose data is copied. user_id, in the path, receives the copy. |
| `on_name_clash` | string | no | one of `suffix`, `merge`, `skip` | A record whose name the target already has: suffix (the default) copies it with " (from <source's name>)" added; merge puts its items into the target's record of that name where the part supports it, and is suffix elsewhere; skip leaves it out. |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `dry_run` | boolean | yes |  |  |
| `not_copied` | array of [`UserDataNotCopied`](#userdatanotcopied) | yes |  | The kinds of record this app never copies, and why: records shared between people. |
| `parts` | array of [`UserDataPart`](#userdatapart) | yes |  | What each part copied, in the order the app registered them. |

### POST /api/admin/users/{user_id}/delete

Delete an account

Remove an account for good, with its sessions, login link and API keys.

|  |  |
|---|---|
| Who may call | browser session or API key, admins |
| MCP tool | [`admin_delete_user`](mcp.md#admin_delete_user) |
| Errors | 400, 401, 403, 404, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `user_id` | path | integer | yes | at least 1 | The account's id, from GET /api/admin/users (admin_list_users over MCP). |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |
| `moved` | boolean | no |  | true once the account moved to another instance and the import there answered: each kind of record then removes here what the move took along (AUTH-89). |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `ok` | boolean | yes |  |  |
| `removed` | [`Revoked`](#revoked) | yes |  |  |

### POST /api/admin/users/{user_id}/disabled

Disable or enable a user

Switch an account off (disabled: true) or back on (false). Disabling signs it out everywhere and voids its live login link; its API keys stop working while it is off. Reversible. The owner and your own account cannot be disabled.

|  |  |
|---|---|
| Who may call | browser session or API key, admins |
| MCP tool | [`admin_set_user_disabled`](mcp.md#admin_set_user_disabled) |
| Errors | 400, 401, 403, 404, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `user_id` | path | integer | yes | at least 1 | The account's id, from GET /api/admin/users (admin_list_users over MCP). |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |
| `disabled` | boolean | yes |  |  |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `ok` | boolean | yes |  |  |

### POST /api/admin/users/{user_id}/expiry

Set when an account expires

expires_at is when the account stops working (RFC 3339), or null for never. Once it passes the account counts as disabled: sign-in, its sessions and its keys stop, and housekeeping disables it and revokes its access. A later expiry does not re-enable an account housekeeping already disabled. It must be in the future. The owner's account never expires, nobody sets their own, and only the owner sets an admin's.

|  |  |
|---|---|
| Who may call | browser session or API key, admins |
| MCP tool | [`admin_set_user_expiry`](mcp.md#admin_set_user_expiry) |
| Errors | 400, 401, 403, 404, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `user_id` | path | integer | yes | at least 1 | The account's id, from GET /api/admin/users (admin_list_users over MCP). |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |
| `expires_at` | string (date-time) or null | yes |  | When the account stops working (RFC 3339), or null for never. |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `expires_at` | string (date-time) or null | yes |  | null when it never expires. |
| `ok` | boolean | yes |  |  |

### POST /api/admin/users/{user_id}/export

Export an account's data to move it

Everything the account made in the app (its themes and shortcuts, its files, and the app's own records), as one bundle for POST /api/admin/users/{user_id}/import on another instance of this app. Read from one snapshot and streamed as it is made. Sessions, API keys, login, invite and view links, webhooks, mirrors, the password, the PIN and two-factor never leave. Nothing changes here: moving is export, import, then deleting this account. The bundle holds the account's data in the clear, so whoever relays it keeps it no longer than the import takes. 409 for the owner, an owner seat or a service account; the owner rule applies.

|  |  |
|---|---|
| Who may call | browser session or API key, admins |
| MCP tool | None, HTTP only: a transfer bundle is a binary stream |
| Errors | 400, 401, 403, 404, 409, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `user_id` | path | integer | yes | at least 1 | The account's id, from GET /api/admin/users (admin_list_users over MCP). |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |

**Reply 200**: The bundle: a gzip'd tar of manifest.json, files/<file id> and parts/<part>.jsonl

Raw bytes, as `application/x-transfer+gzip`.

### POST /api/admin/users/{user_id}/import

Import an account's data from another instance

The body is a bundle from POST /api/admin/users/{user_id}/export on another instance of this app, sent as it came; it is exempt from server.body_limit_bytes and capped at transfer.max_bytes, as sent and as unpacked (413 too_large). Every record arrives as a new one of user_id's, with a new id, in one step: all of it or none. Themes and shortcuts arrive only in an account with none of its own. 400 bad_bundle for a bundle that is not well formed; 409 format_unsupported, app_mismatch or unknown_part for one this app cannot read; 413 instance_quota when the files would pass the instance's storage. 409 for the owner, an owner seat or a service account; the owner rule applies. dry_run=true reads it all and writes nothing.

|  |  |
|---|---|
| Who may call | browser session or API key, admins |
| MCP tool | None, HTTP only: a transfer bundle is a binary stream |
| Errors | 400, 401, 403, 404, 409, 413, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `user_id` | path | integer | yes | at least 1 | The account's id, from GET /api/admin/users (admin_list_users over MCP). |
| `on_name_clash` | query | string | no |  | A record whose name the account already has: suffix (the default) imports it with " (from <exported account's name>)" added; merge puts its items into the account's record of that name where the part supports it, and is suffix elsewhere; skip leaves it out. |
| `dry_run` | query | string | no |  | true reads the whole bundle and says what would be imported, and writes nothing; false (the default) imports it. |
| `X-CSRF-Token` | header | string | no |  | From GET /api/me. Browser sessions only. |

**Request body**

Raw bytes, as `application/x-transfer+gzip`.

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `dry_run` | boolean | yes |  |  |
| `not_transferred` | array of [`UserDataNotCopied`](#userdatanotcopied) | yes |  | The kinds of record that did not move, and why: shared between people, or not transferable yet. |
| `parts` | array of [`TransferPart`](#transferpart) | yes |  | What each part imported, in the order the app registered them. |

### POST /api/admin/users/{user_id}/reissue-login

A new login link for an account

For someone who lost their device or their link: a fresh login link for their account.

|  |  |
|---|---|
| Who may call | browser session or API key, admins |
| MCP tool | [`admin_reissue_login`](mcp.md#admin_reissue_login) |
| Errors | 400, 401, 403, 404, 409, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `user_id` | path | integer | yes | at least 1 | The account's id, from GET /api/admin/users (admin_list_users over MCP). |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |
| `expires_in_minutes` | integer or null | no | 0 to 525600 | 0 never expires. Default auth.login_token_ttl_seconds for a link that works once, auth.multi_use_login_token_ttl_seconds otherwise. |
| `max_uses` | integer or null | no | 0 to 1000 | Sign-ins the link allows: 1-1000, or 0 for unlimited. Default 1. |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `expires_at` | string (date-time) or null | yes |  | null when it never expires. |
| `expires_in_seconds` | integer | yes |  | 0 when it never expires. |
| `login_path` | string | yes |  | Path of the login link. A credential: treat it like a password. |
| `max_uses` | integer | yes |  | 0 when unlimited. |
| `unlimited` | boolean | yes |  |  |

### POST /api/admin/users/{user_id}/rename

Rename someone

Change another account's display name (1-80 characters). Only the owner, or an instance admin, renames an admin. expect, when given, is the name you think it has now; if it changed meanwhile the rename is refused with the current name.

|  |  |
|---|---|
| Who may call | browser session or API key, admins |
| MCP tool | [`admin_rename_user`](mcp.md#admin_rename_user) |
| Errors | 400, 401, 403, 404, 409, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `user_id` | path | integer | yes | at least 1 | The account's id, from GET /api/admin/users (admin_list_users over MCP). |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |
| `display_name` | string | yes | 1 to 80 characters | 1-80 characters. |
| `expect` | string or null | no |  | The name you think they have. Answers 409 if it is another. |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `display_name` | string | yes |  |  |
| `ok` | boolean | yes |  |  |

### POST /api/admin/users/{user_id}/reset-two-factor

Turn off an account's two-factor

For someone who lost both their phone and their recovery codes: switches their two-factor sign-in off so a login link lets them in again. Only the owner resets an admin's; the owner's is reset from a shell.

|  |  |
|---|---|
| Who may call | browser session or API key, admins |
| MCP tool | [`admin_reset_two_factor`](mcp.md#admin_reset_two_factor) |
| Errors | 400, 401, 403, 404, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `user_id` | path | integer | yes | at least 1 | The account's id, from GET /api/admin/users (admin_list_users over MCP). |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `ok` | boolean | yes |  |  |

### POST /api/admin/users/{user_id}/revoke-access

Revoke a user's access

For an account that may be compromised: ends every session and voids its live login link and every API key it holds, at once.

|  |  |
|---|---|
| Who may call | browser session or API key, admins |
| MCP tool | [`admin_revoke_access`](mcp.md#admin_revoke_access) |
| Errors | 400, 401, 403, 404, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `user_id` | path | integer | yes | at least 1 | The account's id, from GET /api/admin/users (admin_list_users over MCP). |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `ok` | boolean | yes |  |  |
| `revoked` | [`Revoked`](#revoked) | yes |  |  |

### POST /api/admin/users/{user_id}/role

Change an account's role

Make an account an admin, an ordinary user, or a viewer, who may read but change nothing. Only the owner takes an admin's rights away; the owner is always an admin, and nobody changes their own role. Becoming an admin ends the account's sessions and live login link. Inside an instance, only the owner makes or unmakes an instance_admin, and an instance_admin may take an admin's rights away.

|  |  |
|---|---|
| Who may call | browser session or API key, admins |
| MCP tool | [`admin_set_user_role`](mcp.md#admin_set_user_role) |
| Errors | 400, 401, 403, 404, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `user_id` | path | integer | yes | at least 1 | The account's id, from GET /api/admin/users (admin_list_users over MCP). |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |
| `role` | string | yes | one of `instance_admin`, `admin`, `user`, `viewer` |  |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `ok` | boolean | yes |  |  |
| `role` | string | yes |  |  |

### GET /api/admin/users/{user_id}/sessions

An account's signed-in devices

Where an account is signed in: every session, with when it started and was last seen. Addresses are shown to the owner and service accounts only. Nobody sees the owner's, and only the owner sees another admin's.

|  |  |
|---|---|
| Who may call | browser session or API key, admins |
| MCP tool | [`admin_list_user_sessions`](mcp.md#admin_list_user_sessions) |
| Errors | 400, 401, 403, 404, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `user_id` | path | integer | yes | at least 1 | The account's id, from GET /api/admin/users (admin_list_users over MCP). |
| `limit` | query | integer | no | 1 to 1000; default `200` | Rows to return. Default 200. |
| `offset` | query | integer | no | at least 0 | Rows to skip: the next value of the previous page. |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `next` | integer or null | yes |  | Offset of the next page, or null on the last one. |
| `sessions` | array of [`Session`](#session) | yes |  |  |
| `total` | integer | yes |  |  |

### POST /api/admin/users/{user_id}/sessions/{session_id}/revoke

Sign out one of an account's devices

|  |  |
|---|---|
| Who may call | browser session or API key, admins |
| MCP tool | [`admin_revoke_user_session`](mcp.md#admin_revoke_user_session) |
| Errors | 400, 401, 403, 404, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `user_id` | path | integer | yes | at least 1 | The account's id, from GET /api/admin/users (admin_list_users over MCP). |
| `session_id` | path | string | yes |  | The device's id, from GET /api/account/sessions or GET /api/admin/users/{user_id}/sessions (list_my_sessions or admin_list_user_sessions over MCP). |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `ok` | boolean | yes |  |  |

### POST /api/admin/users/{user_id}/theme

Give an account a theme

Put one theme (the Theme schema) on another account and make it the one it uses. It starts from the list the account sees now (its own, else the defaults, else the built-in ones), replaces the theme with the same id or adds it at the end (at most 40), and saves that as the account's own list. Only the owner does this to an admin, and nobody to the owner.

|  |  |
|---|---|
| Who may call | browser session or API key, admins |
| MCP tool | [`admin_set_user_theme`](mcp.md#admin_set_user_theme) |
| Errors | 400, 401, 403, 404, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `user_id` | path | integer | yes | at least 1 | The account's id, from GET /api/admin/users (admin_list_users over MCP). |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |
| `theme` | [`Theme`](#theme) | yes |  | The theme to put on the account and make its pick, in the Theme schema. One with the same id replaces it. |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `ok` | boolean | yes |  |  |
| `theme_id` | string | yes |  | The theme the account now uses. |

### GET /api/admin/users/{user_id}/view-links

An account's view links

The account's view links, newest first, with what each allows and whether it still opens the account. Revoked and expired ones stay listed for 30 days.

|  |  |
|---|---|
| Who may call | browser session or API key, admins |
| MCP tool | [`admin_list_view_links`](mcp.md#admin_list_view_links) |
| Errors | 400, 401, 403, 404, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `user_id` | path | integer | yes | at least 1 | The account's id, from GET /api/admin/users (admin_list_users over MCP). |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `links` | array of [`ViewLink`](#viewlink) | yes |  | Newest first, revoked and expired ones included for 30 days. |

### POST /api/admin/users/{user_id}/view-links

Make a view link to an account

A link that shows the account to whoever opens it, read-only, with no sign-in: what the person sees, minus their sign-in settings. It lasts 7 days and any number of visits unless you say otherwise. The owner rule applies; an owner seat and a service account have none. The path is shown only now.

|  |  |
|---|---|
| Who may call | browser session or API key, admins |
| MCP tool | [`admin_create_view_link`](mcp.md#admin_create_view_link) |
| Errors | 400, 401, 403, 404, 409, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `user_id` | path | integer | yes | at least 1 | The account's id, from GET /api/admin/users (admin_list_users over MCP). |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `auto_open` | boolean | no |  | Open the view as soon as the link is visited, without the visitor pressing Open view. Needs max_uses 0 (unlimited). Default false. |
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |
| `expires_in_minutes` | integer or null | no | 0 to 525600 | 0 never expires. Default 10080 (7 days). |
| `label` | string | no | at most 80 characters | What the link is for, shown in the list of links. At most 80 characters. |
| `max_uses` | integer or null | no | 0 to 1000 | Visits the link allows: 1-1000, or 0 (the default) for unlimited. |
| `show_banner` | boolean | no |  | Show the visitor a banner saying whose account this is, read-only, with a Stop viewing button. Default false: the view is read-only either way, with nothing saying so. |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `link` | [`ViewLink`](#viewlink) | yes |  |  |
| `view_path` | string | yes |  | Path of the view link. Anyone holding it sees the account read-only: treat it like a password. Shown only now. |

### POST /api/admin/users/{user_id}/view-links/{link_id}/revoke

Stop an account's view link

The link stops working, and every view it has open ends. The owner rule applies.

|  |  |
|---|---|
| Who may call | browser session or API key, admins |
| MCP tool | [`admin_revoke_view_link`](mcp.md#admin_revoke_view_link) |
| Errors | 400, 401, 403, 404, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `user_id` | path | integer | yes | at least 1 | The account's id, from GET /api/admin/users (admin_list_users over MCP). |
| `link_id` | path | string | yes | 1 to 64 characters | The link's id, from the list of the account's view links. |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `ended` | integer | yes |  | Views it had open, now ended. |
| `link` | [`ViewLink`](#viewlink) | yes |  |  |

### POST /api/bulk/admin/users/cancel-login-link

Stop an account's login link working, for many at once

Runs POST /api/admin/users/{user_id}/cancel-login-link once per item: items holds each one's id and fields, shared the fields they have in common (an item's own win). Each runs as that route would, in order, and one failing does not stop the rest; the reply says how each went. At most 100 items.

|  |  |
|---|---|
| Who may call | browser session or API key, admins |
| MCP tool | [`admin_cancel_login_link_bulk`](mcp.md#admin_cancel_login_link_bulk) |
| Errors | 400, 401, 403, 429, 503 |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |
| `items` | array of object | yes |  | One entry per thing to change: its id, and any field that differs from shared. |
| `items[].user_id` | integer | yes | at least 1 | The account's id, from GET /api/admin/users (admin_list_users over MCP). |
| `shared` | object | no |  | Fields every item gets, unless the item sets its own. |

**Reply 200**: Success

[`BulkReply`](#bulkreply).

### POST /api/bulk/admin/users/delete

Delete an account, for many at once

Runs POST /api/admin/users/{user_id}/delete once per item: items holds each one's id and fields, shared the fields they have in common (an item's own win). Each runs as that route would, in order, and one failing does not stop the rest; the reply says how each went. At most 100 items.

|  |  |
|---|---|
| Who may call | browser session or API key, admins |
| MCP tool | [`admin_delete_user_bulk`](mcp.md#admin_delete_user_bulk) |
| Errors | 400, 401, 403, 429, 503 |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |
| `items` | array of object | yes |  | One entry per thing to change: its id, and any field that differs from shared. |
| `items[].moved` | boolean | no |  | true once the account moved to another instance and the import there answered: each kind of record then removes here what the move took along (AUTH-89). |
| `items[].user_id` | integer | yes | at least 1 | The account's id, from GET /api/admin/users (admin_list_users over MCP). |
| `shared` | object | no |  | Fields every item gets, unless the item sets its own. |
| `shared.moved` | boolean | no |  | true once the account moved to another instance and the import there answered: each kind of record then removes here what the move took along (AUTH-89). |

**Reply 200**: Success

[`BulkReply`](#bulkreply).

### POST /api/bulk/admin/users/disabled

Disable or enable a user, for many at once

Runs POST /api/admin/users/{user_id}/disabled once per item: items holds each one's id and fields, shared the fields they have in common (an item's own win). Each runs as that route would, in order, and one failing does not stop the rest; the reply says how each went. At most 100 items.

|  |  |
|---|---|
| Who may call | browser session or API key, admins |
| MCP tool | [`admin_set_user_disabled_bulk`](mcp.md#admin_set_user_disabled_bulk) |
| Errors | 400, 401, 403, 429, 503 |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |
| `items` | array of object | yes |  | One entry per thing to change: its id, and any field that differs from shared. |
| `items[].disabled` | boolean | no |  |  |
| `items[].user_id` | integer | yes | at least 1 | The account's id, from GET /api/admin/users (admin_list_users over MCP). |
| `shared` | object | no |  | Fields every item gets, unless the item sets its own. |
| `shared.disabled` | boolean | no |  |  |

**Reply 200**: Success

[`BulkReply`](#bulkreply).

### POST /api/bulk/admin/users/reset-two-factor

Turn off an account's two-factor, for many at once

Runs POST /api/admin/users/{user_id}/reset-two-factor once per item: items holds each one's id and fields, shared the fields they have in common (an item's own win). Each runs as that route would, in order, and one failing does not stop the rest; the reply says how each went. At most 100 items.

|  |  |
|---|---|
| Who may call | browser session or API key, admins |
| MCP tool | [`admin_reset_two_factor_bulk`](mcp.md#admin_reset_two_factor_bulk) |
| Errors | 400, 401, 403, 404, 429, 503 |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |
| `items` | array of object | yes |  | One entry per thing to change: its id, and any field that differs from shared. |
| `items[].user_id` | integer | yes | at least 1 | The account's id, from GET /api/admin/users (admin_list_users over MCP). |
| `shared` | object | no |  | Fields every item gets, unless the item sets its own. |

**Reply 200**: Success

[`BulkReply`](#bulkreply).

### POST /api/bulk/admin/users/revoke-access

Revoke a user's access, for many at once

Runs POST /api/admin/users/{user_id}/revoke-access once per item: items holds each one's id and fields, shared the fields they have in common (an item's own win). Each runs as that route would, in order, and one failing does not stop the rest; the reply says how each went. At most 100 items.

|  |  |
|---|---|
| Who may call | browser session or API key, admins |
| MCP tool | [`admin_revoke_access_bulk`](mcp.md#admin_revoke_access_bulk) |
| Errors | 400, 401, 403, 429, 503 |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |
| `items` | array of object | yes |  | One entry per thing to change: its id, and any field that differs from shared. |
| `items[].user_id` | integer | yes | at least 1 | The account's id, from GET /api/admin/users (admin_list_users over MCP). |
| `shared` | object | no |  | Fields every item gets, unless the item sets its own. |

**Reply 200**: Success

[`BulkReply`](#bulkreply).

### POST /api/bulk/admin/users/role

Change an account's role, for many at once

Runs POST /api/admin/users/{user_id}/role once per item: items holds each one's id and fields, shared the fields they have in common (an item's own win). Each runs as that route would, in order, and one failing does not stop the rest; the reply says how each went. At most 100 items.

|  |  |
|---|---|
| Who may call | browser session or API key, admins |
| MCP tool | [`admin_set_user_role_bulk`](mcp.md#admin_set_user_role_bulk) |
| Errors | 400, 401, 403, 429, 503 |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |
| `items` | array of object | yes |  | One entry per thing to change: its id, and any field that differs from shared. |
| `items[].role` | string | no | one of `instance_admin`, `admin`, `user`, `viewer` |  |
| `items[].user_id` | integer | yes | at least 1 | The account's id, from GET /api/admin/users (admin_list_users over MCP). |
| `shared` | object | no |  | Fields every item gets, unless the item sets its own. |
| `shared.role` | string | no | one of `instance_admin`, `admin`, `user`, `viewer` |  |

**Reply 200**: Success

[`BulkReply`](#bulkreply).

### POST /api/bulk/admin/users/sessions/revoke

Sign out one of an account's devices, for many at once

Runs POST /api/admin/users/{user_id}/sessions/{session_id}/revoke once per item: items holds each one's id and fields, shared the fields they have in common (an item's own win). Each runs as that route would, in order, and one failing does not stop the rest; the reply says how each went. At most 100 items.

|  |  |
|---|---|
| Who may call | browser session or API key, admins |
| MCP tool | [`admin_revoke_user_session_bulk`](mcp.md#admin_revoke_user_session_bulk) |
| Errors | 400, 401, 403, 429, 503 |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |
| `items` | array of object | yes |  | One entry per thing to change: its id, and any field that differs from shared. |
| `items[].session_id` | string | yes |  | The device's id, from GET /api/account/sessions or GET /api/admin/users/{user_id}/sessions (list_my_sessions or admin_list_user_sessions over MCP). |
| `items[].user_id` | integer | yes | at least 1 | The account's id, from GET /api/admin/users (admin_list_users over MCP). |
| `shared` | object | no |  | Fields every item gets, unless the item sets its own. |

**Reply 200**: Success

[`BulkReply`](#bulkreply).

## Invite links

| Method | Path | Summary | Who may call |
|---|---|---|---|
| GET | [`/api/admin/invite-links`](#get-apiadmininvite-links) | List invite links | browser session or API key, admins |
| POST | [`/api/admin/invite-links`](#post-apiadmininvite-links) | Create an invite link | browser session or API key, admins |
| POST | [`/api/admin/invite-links/{link_id}/delete`](#post-apiadmininvite-linkslink_iddelete) | Delete an invite link | browser session or API key, admins |
| POST | [`/api/admin/invite-links/{link_id}/limits`](#post-apiadmininvite-linkslink_idlimits) | Change an invite link's places and expiry | browser session or API key, admins |
| POST | [`/api/admin/invite-links/{link_id}/rename`](#post-apiadmininvite-linkslink_idrename) | Rename an invite link | browser session or API key, admins |
| POST | [`/api/admin/invite-links/{link_id}/restore`](#post-apiadmininvite-linkslink_idrestore) | Undo deleting an invite link | browser session or API key, admins |
| POST | [`/api/admin/invite-links/{link_id}/revoke`](#post-apiadmininvite-linkslink_idrevoke) | Switch off an invite link | browser session or API key, admins |
| POST | [`/api/admin/invite-links/{link_id}/switch-on`](#post-apiadmininvite-linkslink_idswitch-on) | Switch an invite link back on | browser session or API key, admins |
| POST | [`/api/bulk/admin/invite-links/delete`](#post-apibulkadmininvite-linksdelete) | Delete an invite link, for many at once | browser session or API key, admins |
| POST | [`/api/bulk/admin/invite-links/restore`](#post-apibulkadmininvite-linksrestore) | Undo deleting an invite link, for many at once | browser session or API key, admins |
| POST | [`/api/bulk/admin/invite-links/revoke`](#post-apibulkadmininvite-linksrevoke) | Switch off an invite link, for many at once | browser session or API key, admins |
| POST | [`/api/bulk/admin/invite-links/switch-on`](#post-apibulkadmininvite-linksswitch-on) | Switch an invite link back on, for many at once | browser session or API key, admins |
| POST | [`/api/join/claim`](#post-apijoinclaim) | Sign in as an existing account | anyone |
| POST | [`/api/join/create`](#post-apijoincreate) | Join as a new account | anyone |
| POST | [`/api/join/info`](#post-apijoininfo) | What an invite link is | anyone |
| POST | [`/api/join/match`](#post-apijoinmatch) | Accounts matching a name | anyone |

### GET /api/admin/invite-links

List invite links

Group invite links, a page at a time: label, places used and left, expiry, and whether each still works. The links themselves are never shown again after creation. next is the offset of the following page, or null on the last one.

|  |  |
|---|---|
| Who may call | browser session or API key, admins |
| MCP tool | [`admin_list_invite_links`](mcp.md#admin_list_invite_links) |
| Errors | 400, 401, 403, 404, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `limit` | query | integer | no | 1 to 1000; default `200` | Rows to return. Default 200. |
| `offset` | query | integer | no | at least 0 | Rows to skip: the next value of the previous page. |
| `q` | query | string | no |  | Keep links whose label or maker contains this, in any case. |
| `sort` | query | string | no | one of `label`, `used`, `expires_at` | Field to sort the whole list by. Rows without it go last. |
| `dir` | query | string | no | one of `asc`, `desc` | Default asc. |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `invite_links` | array of [`InviteLink`](#invitelink) | yes |  |  |
| `next` | integer or null | yes |  | Offset of the next page, or null on the last one. |
| `total` | integer | yes |  |  |

### POST /api/admin/invite-links

Create an invite link

One link for a group: each person who opens it joins as a new account with role (user, the default, or viewer), up to max_uses people, for days days.

|  |  |
|---|---|
| Who may call | browser session or API key, admins |
| MCP tool | [`admin_create_invite_link`](mcp.md#admin_create_invite_link) |
| Errors | 400, 401, 403, 404, 429, 503 |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |
| `days` | integer | yes | 1 to 365 |  |
| `label` | string | yes | 1 to 80 characters |  |
| `max_uses` | integer | yes | 1 to 1000 |  |
| `role` | string | no | one of `user`, `viewer`; default `user` | The role each person who joins gets: user, or viewer (reads only). |

**Reply 201**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `created_by` | integer | yes |  |  |
| `created_by_name` | string | no |  |  |
| `expires_at` | string (date-time) | yes |  |  |
| `id` | string | yes |  |  |
| `join_path` | string | yes |  | The link to hand out, shown in this response only. A credential: treat it like a password. |
| `label` | string | yes |  |  |
| `live` | boolean | yes |  |  |
| `max_uses` | integer | yes |  |  |
| `remaining` | integer | yes |  |  |
| `revoked` | boolean | yes |  |  |
| `role` | string | yes | one of `user`, `viewer` | The role each person who joins gets. |
| `used` | integer | yes |  |  |

### POST /api/admin/invite-links/{link_id}/delete

Delete an invite link

Take an invite link off the list and stop it working. The accounts it made stay.

|  |  |
|---|---|
| Who may call | browser session or API key, admins |
| MCP tool | [`admin_delete_invite_link`](mcp.md#admin_delete_invite_link) |
| Errors | 400, 401, 403, 404, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `link_id` | path | string | yes |  | The link's id, from GET /api/admin/invite-links (admin_list_invite_links over MCP). |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `ok` | boolean | yes |  |  |

### POST /api/admin/invite-links/{link_id}/limits

Change an invite link's places and expiry

Set how many people the link may take in (never fewer than have joined) and, when days is given, a new expiry counted from now. The link then counts as this key's: revoking the key switches it off.

|  |  |
|---|---|
| Who may call | browser session or API key, admins |
| MCP tool | [`admin_set_invite_link_limits`](mcp.md#admin_set_invite_link_limits) |
| Errors | 400, 401, 403, 404, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `link_id` | path | string | yes |  | The link's id, from GET /api/admin/invite-links (admin_list_invite_links over MCP). |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |
| `days` | integer or null | no | 1 to 365 | Counted from now. Leave out to keep the expiry. |
| `max_uses` | integer | yes | 1 to 1000 | Not fewer than have joined. |

**Reply 200**: Success

[`InviteLink`](#invitelink).

### POST /api/admin/invite-links/{link_id}/rename

Rename an invite link

Change the label people see on an invite link's join page (1-80 characters). expect, when given, is the label you think it has now.

|  |  |
|---|---|
| Who may call | browser session or API key, admins |
| MCP tool | [`admin_rename_invite_link`](mcp.md#admin_rename_invite_link) |
| Errors | 400, 401, 403, 404, 409, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `link_id` | path | string | yes |  | The link's id, from GET /api/admin/invite-links (admin_list_invite_links over MCP). |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |
| `expect` | string or null | no |  | The label you think it has. Answers 409 if it has another. |
| `label` | string | yes | 1 to 80 characters | 1-80 characters. |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `label` | string | yes |  |  |
| `ok` | boolean | yes |  |  |

### POST /api/admin/invite-links/{link_id}/restore

Undo deleting an invite link

Bring back an invite link deleted in the last few minutes, working as before. The link then counts as this key's: revoking the key switches it off.

|  |  |
|---|---|
| Who may call | browser session or API key, admins |
| MCP tool | [`admin_restore_invite_link`](mcp.md#admin_restore_invite_link) |
| Errors | 400, 401, 403, 404, 409, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `link_id` | path | string | yes |  | The link's id, from GET /api/admin/invite-links (admin_list_invite_links over MCP). |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |

**Reply 200**: Success

[`InviteLink`](#invitelink).

### POST /api/admin/invite-links/{link_id}/revoke

Switch off an invite link

Stop an invite link from letting anyone else join or sign in through it. Accounts it already made keep working. Cannot be switched back on.

|  |  |
|---|---|
| Who may call | browser session or API key, admins |
| MCP tool | [`admin_revoke_invite_link`](mcp.md#admin_revoke_invite_link) |
| Errors | 400, 401, 403, 404, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `link_id` | path | string | yes |  | The link's id, from GET /api/admin/invite-links (admin_list_invite_links over MCP). |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `ok` | boolean | yes |  |  |

### POST /api/admin/invite-links/{link_id}/switch-on

Switch an invite link back on

|  |  |
|---|---|
| Who may call | browser session or API key, admins |
| MCP tool | [`admin_switch_on_invite_link`](mcp.md#admin_switch_on_invite_link) |
| Errors | 400, 401, 403, 404, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `link_id` | path | string | yes |  | The link's id, from GET /api/admin/invite-links (admin_list_invite_links over MCP). |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |

**Reply 200**: Success

[`InviteLink`](#invitelink).

### POST /api/bulk/admin/invite-links/delete

Delete an invite link, for many at once

Runs POST /api/admin/invite-links/{link_id}/delete once per item: items holds each one's id and fields, shared the fields they have in common (an item's own win). Each runs as that route would, in order, and one failing does not stop the rest; the reply says how each went. At most 100 items.

|  |  |
|---|---|
| Who may call | browser session or API key, admins |
| MCP tool | [`admin_delete_invite_link_bulk`](mcp.md#admin_delete_invite_link_bulk) |
| Errors | 400, 401, 403, 404, 429, 503 |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |
| `items` | array of object | yes |  | One entry per thing to change: its id, and any field that differs from shared. |
| `items[].link_id` | string | yes |  | The link's id, from GET /api/admin/invite-links (admin_list_invite_links over MCP). |
| `shared` | object | no |  | Fields every item gets, unless the item sets its own. |

**Reply 200**: Success

[`BulkReply`](#bulkreply).

### POST /api/bulk/admin/invite-links/restore

Undo deleting an invite link, for many at once

Runs POST /api/admin/invite-links/{link_id}/restore once per item: items holds each one's id and fields, shared the fields they have in common (an item's own win). Each runs as that route would, in order, and one failing does not stop the rest; the reply says how each went. At most 100 items.

|  |  |
|---|---|
| Who may call | browser session or API key, admins |
| MCP tool | [`admin_restore_invite_link_bulk`](mcp.md#admin_restore_invite_link_bulk) |
| Errors | 400, 401, 403, 404, 429, 503 |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |
| `items` | array of object | yes |  | One entry per thing to change: its id, and any field that differs from shared. |
| `items[].link_id` | string | yes |  | The link's id, from GET /api/admin/invite-links (admin_list_invite_links over MCP). |
| `shared` | object | no |  | Fields every item gets, unless the item sets its own. |

**Reply 200**: Success

[`BulkReply`](#bulkreply).

### POST /api/bulk/admin/invite-links/revoke

Switch off an invite link, for many at once

Runs POST /api/admin/invite-links/{link_id}/revoke once per item: items holds each one's id and fields, shared the fields they have in common (an item's own win). Each runs as that route would, in order, and one failing does not stop the rest; the reply says how each went. At most 100 items.

|  |  |
|---|---|
| Who may call | browser session or API key, admins |
| MCP tool | [`admin_revoke_invite_link_bulk`](mcp.md#admin_revoke_invite_link_bulk) |
| Errors | 400, 401, 403, 404, 429, 503 |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |
| `items` | array of object | yes |  | One entry per thing to change: its id, and any field that differs from shared. |
| `items[].link_id` | string | yes |  | The link's id, from GET /api/admin/invite-links (admin_list_invite_links over MCP). |
| `shared` | object | no |  | Fields every item gets, unless the item sets its own. |

**Reply 200**: Success

[`BulkReply`](#bulkreply).

### POST /api/bulk/admin/invite-links/switch-on

Switch an invite link back on, for many at once

Runs POST /api/admin/invite-links/{link_id}/switch-on once per item: items holds each one's id and fields, shared the fields they have in common (an item's own win). Each runs as that route would, in order, and one failing does not stop the rest; the reply says how each went. At most 100 items.

|  |  |
|---|---|
| Who may call | browser session or API key, admins |
| MCP tool | [`admin_switch_on_invite_link_bulk`](mcp.md#admin_switch_on_invite_link_bulk) |
| Errors | 400, 401, 403, 404, 429, 503 |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |
| `items` | array of object | yes |  | One entry per thing to change: its id, and any field that differs from shared. |
| `items[].link_id` | string | yes |  | The link's id, from GET /api/admin/invite-links (admin_list_invite_links over MCP). |
| `shared` | object | no |  | Fields every item gets, unless the item sets its own. |

**Reply 200**: Success

[`BulkReply`](#bulkreply).

### POST /api/join/claim

Sign in as an existing account

|  |  |
|---|---|
| Who may call | anyone |
| Errors | 400, 403, 404, 429, 503 |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `credential` | string | yes |  |  |
| `display_name` | string | no |  |  |
| `pin` | string | no |  |  |
| `user_id` | integer | no |  |  |

**Reply 200**: Success

[`Joined`](#joined).

### POST /api/join/create

Join as a new account

|  |  |
|---|---|
| Who may call | anyone |
| Errors | 400, 403, 404, 409, 429, 503 |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `credential` | string | yes |  |  |
| `display_name` | string | no |  |  |
| `pin` | string | no |  |  |
| `user_id` | integer | no |  |  |

**Reply 201**: Success

[`Joined`](#joined).

### POST /api/join/info

What an invite link is

|  |  |
|---|---|
| Who may call | anyone |
| Errors | 400, 403, 404, 429, 503 |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `credential` | string | yes |  |  |
| `display_name` | string | no |  |  |
| `pin` | string | no |  |  |
| `user_id` | integer | no |  |  |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `label` | string | yes |  |  |
| `remaining` | integer | yes |  |  |

### POST /api/join/match

Accounts matching a name

|  |  |
|---|---|
| Who may call | anyone |
| Errors | 400, 403, 404, 429, 503 |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `credential` | string | yes |  |  |
| `display_name` | string | no |  |  |
| `pin` | string | no |  |  |
| `user_id` | integer | no |  |  |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `can_create` | boolean | yes |  |  |
| `matches` | array of object | yes |  |  |
| `matches[].display_name` | string | yes |  |  |
| `matches[].has_pin` | boolean | yes |  |  |
| `matches[].id` | integer | yes |  |  |

## Owner

| Method | Path | Summary | Who may call |
|---|---|---|---|
| GET | [`/api/owner/jobs`](#get-apiownerjobs) | Background jobs | browser session only, the owner |
| POST | [`/api/owner/jobs/{name}/run`](#post-apiownerjobsnamerun) | Run a job now | browser session only, the owner |
| GET | [`/api/owner/logs/days`](#get-apiownerlogsdays) | The days on record | browser session only, instance admins and the owner |
| GET | [`/api/owner/logs/days/{date}`](#get-apiownerlogsdaysdate) | One day's entries | browser session only, instance admins and the owner |
| POST | [`/api/owner/logs/days/{date}/delete`](#post-apiownerlogsdaysdatedelete) | Delete one day | browser session only, the owner |
| GET | [`/api/owner/logs/days/{date}/download`](#get-apiownerlogsdaysdatedownload) | One day's entries as a file | browser session only, instance admins and the owner |
| GET | [`/api/owner/logs/ip-names`](#get-apiownerlogsip-names) | What the owner calls addresses | browser session only, instance admins and the owner |
| POST | [`/api/owner/logs/ip-names`](#post-apiownerlogsip-names) | Name an address or a range, or rename one | browser session only, instance admins and the owner |
| POST | [`/api/owner/logs/ip-names/delete`](#post-apiownerlogsip-namesdelete) | Take a name off an address or a range | browser session only, instance admins and the owner |
| POST | [`/api/owner/logs/prune`](#post-apiownerlogsprune) | Apply the retention rules now | browser session only, the owner |
| GET | [`/api/owner/logs/stream`](#get-apiownerlogsstream) | New log entries as they happen | browser session only, instance admins and the owner |
| GET | [`/api/owner/portal`](#get-apiownerportal) | ProjectPortal's accounts | browser session only, the owner |
| POST | [`/api/owner/portal/connect`](#post-apiownerportalconnect) | Connect ProjectPortal | browser session only, the owner |
| POST | [`/api/owner/portal/disconnect`](#post-apiownerportaldisconnect) | Disconnect ProjectPortal | browser session only, the owner |
| POST | [`/api/owner/portal/owner-sign-in`](#post-apiownerportalowner-sign-in) | Let ProjectPortal sign you in | browser session only, the owner |
| GET | [`/api/owner/settings`](#get-apiownersettings) | config.yaml, as a form | browser session only, the owner |
| POST | [`/api/owner/settings`](#post-apiownersettings) | Save settings | browser session only, the owner |
| POST | [`/api/owner/users/{user_id}/password-access`](#post-apiownerusersuser_idpassword-access) | Allow or block an account's password | browser session only, instance admins and the owner |
| POST | [`/api/portal/owner-login-link`](#post-apiportalowner-login-link) | A login link for the owner, for ProjectPortal | API key only, admins |

### GET /api/owner/jobs

Background jobs

|  |  |
|---|---|
| Who may call | browser session only, the owner |
| Errors | 404, 429, 503 |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `jobs` | array of [`Job`](#job) | yes |  |  |

### POST /api/owner/jobs/{name}/run

Run a job now

|  |  |
|---|---|
| Who may call | browser session only, the owner |
| Errors | 400, 403, 404, 409, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `name` | path | string | yes |  | The job's name, from GET /api/owner/jobs. |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |

**Reply 202**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `ok` | boolean | yes |  |  |

### GET /api/owner/logs/days

The days on record

|  |  |
|---|---|
| Who may call | browser session only, instance admins and the owner |
| Errors | 400, 404, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `q` | query | string | no |  | The Logs screen's search. |

**Reply 200**: Success

[`LogDays`](#logdays).

### GET /api/owner/logs/days/{date}

One day's entries

|  |  |
|---|---|
| Who may call | browser session only, instance admins and the owner |
| Errors | 400, 404, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `date` | path | string | yes |  | The day's date, from GET /api/owner/logs/days. |
| `q` | query | string | no |  | The Logs screen's search. |
| `before` | query | integer or null | no | at least 0 |  |
| `limit` | query | integer | no | 1 to 1000; default `200` | Rows to return. Default 200. |

**Reply 200**: Success

[`LogDay`](#logday).

### POST /api/owner/logs/days/{date}/delete

Delete one day

|  |  |
|---|---|
| Who may call | browser session only, the owner |
| Errors | 400, 403, 404, 409, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `date` | path | string | yes |  | The day's date, from GET /api/owner/logs/days. |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `deleted` | boolean | yes |  |  |

### GET /api/owner/logs/days/{date}/download

One day's entries as a file

|  |  |
|---|---|
| Who may call | browser session only, instance admins and the owner |
| Errors | 400, 404, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `date` | path | string | yes |  | The day's date, from GET /api/owner/logs/days. |

**Reply 200**: Success

Text, as `application/x-ndjson`.

### GET /api/owner/logs/ip-names

What the owner calls addresses

|  |  |
|---|---|
| Who may call | browser session only, instance admins and the owner |
| Errors | 403, 404, 429, 503 |

**Reply 200**: Success

[`IPNames`](#ipnames).

### POST /api/owner/logs/ip-names

Name an address or a range, or rename one

|  |  |
|---|---|
| Who may call | browser session only, instance admins and the owner |
| Errors | 400, 403, 404, 429, 503 |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |
| `name` | string | yes | 1 to 80 characters |  |
| `target` | string | yes | e.g. `10.0.0.0/24` | An address, or a range such as 10.0.0.0/24. |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `name` | string | yes |  |  |
| `target` | string | yes |  |  |

### POST /api/owner/logs/ip-names/delete

Take a name off an address or a range

|  |  |
|---|---|
| Who may call | browser session only, instance admins and the owner |
| Errors | 400, 403, 404, 429, 503 |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |
| `target` | string | yes | e.g. `10.0.0.0/24` | An address, or a range such as 10.0.0.0/24. |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `deleted` | boolean | yes |  |  |

### POST /api/owner/logs/prune

Apply the retention rules now

|  |  |
|---|---|
| Who may call | browser session only, the owner |
| Errors | 400, 403, 404, 429, 503 |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |

**Reply 200**: Success

[`PruneResult`](#pruneresult).

### GET /api/owner/logs/stream

New log entries as they happen

|  |  |
|---|---|
| Who may call | browser session only, instance admins and the owner |
| Errors | 400, 404, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `q` | query | string | no |  | The Logs screen's search. |

**Reply 200**: Success

Text, as `text/event-stream`.

### GET /api/owner/portal

ProjectPortal's accounts

The service accounts ProjectPortal works through, each with its live keys and when they expire.

|  |  |
|---|---|
| Who may call | browser session only, the owner |
| Errors | 404, 429, 503 |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `accounts` | array of [`PortalAccount`](#portalaccount) | yes |  | Every service account, oldest first. |

### POST /api/owner/portal/connect

Connect ProjectPortal

Makes the service account named name (ProjectPortal when left out) if there is none, and one admin key for it, lasting days (1-365), that may make keys for other accounts and never makes sign-in links for other admins. owner_sign_in true also lets it sign you, the owner, in. Answers with the key and its credential, shown only now: paste it into ProjectPortal as this app's admin key.

|  |  |
|---|---|
| Who may call | browser session only, the owner |
| Errors | 400, 403, 404, 409, 429, 503 |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |
| `days` | integer | yes | 1 to 365 | How long the key lasts, in days. |
| `name` | string | no | 1 to 80 characters; default `ProjectPortal` | The service account's name. Left out: ProjectPortal. |
| `owner_sign_in` | boolean or null | no |  | true lets the account sign you, the owner, in (owner_sign_in); false stops it. Left out: unchanged. |

**Reply 201**: Success

[`NewAPIKey`](#newapikey).

### POST /api/owner/portal/disconnect

Disconnect ProjectPortal

Revokes every key of the service account user_id, and with them every key and link those keys made. The account stays, with no way in, until Connect gives it a key again.

|  |  |
|---|---|
| Who may call | browser session only, the owner |
| Errors | 400, 403, 404, 429, 503 |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |
| `user_id` | integer | yes |  | The service account. |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `ok` | boolean | yes |  |  |
| `revoked` | integer | yes |  | Its keys revoked. The keys and links they made went with them. |

### POST /api/owner/portal/owner-sign-in

Let ProjectPortal sign you in

on true lets the service account user_id make one-time, 15-minute login links for you, the owner, so Join and Open in ProjectPortal sign you in as yourself. on false stops it. Links it already made still work until used or expired; Disconnect voids them.

|  |  |
|---|---|
| Who may call | browser session only, the owner |
| Errors | 400, 403, 404, 429, 503 |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |
| `on` | boolean | yes |  | true lets it make one-time login links for you; false stops it. |
| `user_id` | integer | yes | at least 1 | The service account. |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `ok` | boolean | yes |  |  |

### GET /api/owner/settings

config.yaml, as a form

|  |  |
|---|---|
| Who may call | browser session only, the owner |
| Errors | 404, 429, 503 |

**Reply 200**: Success

[`SettingsSnapshot`](#settingssnapshot).

### POST /api/owner/settings

Save settings

|  |  |
|---|---|
| Who may call | browser session only, the owner |
| Errors | 400, 403, 404, 409, 429, 503 |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `changes` | object | yes |  | Setting paths and their new values. |
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |
| `version` | string | yes |  |  |

**Reply 200**: Success

[`SettingsResult`](#settingsresult).

### POST /api/owner/users/{user_id}/password-access

Allow or block an account's password

|  |  |
|---|---|
| Who may call | browser session only, instance admins and the owner |
| Errors | 400, 403, 404, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `user_id` | path | integer | yes | at least 1 | The account's id, from GET /api/admin/users (admin_list_users over MCP). |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `allowed` | boolean | yes |  |  |
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `ok` | boolean | yes |  |  |
| `password_blocked` | boolean | yes |  |  |

### POST /api/portal/owner-login-link

A login link for the owner, for ProjectPortal

Only a service account's key, and only once the owner switched on "Sign me in from ProjectPortal" for that account (403 otherwise). Answers a login link for the owner that works once, for 15 minutes, and user_id, the owner's id here. Two-factor sign-in still asks for a code.

|  |  |
|---|---|
| Who may call | API key only, admins |
| MCP tool | None, HTTP only: ProjectPortal's own call: a way in as the owner is never an agent's tool. |
| Errors | 400, 401, 403, 404, 429, 503 |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `expires_at` | string (date-time) or null | yes |  | null when it never expires. |
| `expires_in_seconds` | integer | yes |  | 0 when it never expires. |
| `login_path` | string | yes |  | Path of the login link. A credential: treat it like a password. |
| `max_uses` | integer | yes |  | 0 when unlimited. |
| `unlimited` | boolean | yes |  |  |
| `user_id` | integer | yes |  | The owner's account id here. |

## Webhooks

| Method | Path | Summary | Who may call |
|---|---|---|---|
| GET | [`/api/owner/webhooks`](#get-apiownerwebhooks) | Webhooks | browser session only, the owner |
| POST | [`/api/owner/webhooks`](#post-apiownerwebhooks) | Create a webhook | browser session only, the owner |
| GET | [`/api/owner/webhooks/events`](#get-apiownerwebhooksevents) | Events a webhook can ask for | browser session only, the owner |
| POST | [`/api/owner/webhooks/{webhook_id}/delete`](#post-apiownerwebhookswebhook_iddelete) | Delete a webhook | browser session only, the owner |
| GET | [`/api/owner/webhooks/{webhook_id}/deliveries`](#get-apiownerwebhookswebhook_iddeliveries) | Recent deliveries | browser session only, the owner |
| POST | [`/api/owner/webhooks/{webhook_id}/deliveries/{delivery_id}/resend`](#post-apiownerwebhookswebhook_iddeliveriesdelivery_idresend) | Send a failed delivery again | browser session only, the owner |
| POST | [`/api/owner/webhooks/{webhook_id}/enabled`](#post-apiownerwebhookswebhook_idenabled) | Switch a webhook on or off | browser session only, the owner |
| POST | [`/api/owner/webhooks/{webhook_id}/rename`](#post-apiownerwebhookswebhook_idrename) | Rename a webhook | browser session only, the owner |
| POST | [`/api/owner/webhooks/{webhook_id}/restore`](#post-apiownerwebhookswebhook_idrestore) | Undo deleting a webhook | browser session only, the owner |
| POST | [`/api/owner/webhooks/{webhook_id}/rotate-secret`](#post-apiownerwebhookswebhook_idrotate-secret) | Replace a webhook's signing secret | browser session only, the owner |
| POST | [`/api/owner/webhooks/{webhook_id}/target`](#post-apiownerwebhookswebhook_idtarget) | Change a webhook's address and events | browser session only, the owner |
| POST | [`/api/owner/webhooks/{webhook_id}/test`](#post-apiownerwebhookswebhook_idtest) | Send a test event | browser session only, the owner |

### GET /api/owner/webhooks

Webhooks

|  |  |
|---|---|
| Who may call | browser session only, the owner |
| Errors | 400, 404, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `limit` | query | integer | no | 1 to 1000; default `200` | Rows to return. Default 200. |
| `offset` | query | integer | no | at least 0 | Rows to skip: the next value of the previous page. |
| `q` | query | string | no |  | Keep webhooks whose name or address contains this, in any case. |
| `sort` | query | string | no | one of `name`, `url`, `enabled` | Field to sort the whole list by. Rows without it go last. |
| `dir` | query | string | no | one of `asc`, `desc` | Default asc. |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `next` | integer or null | yes |  | Offset of the next page, or null on the last one. |
| `total` | integer | yes |  |  |
| `webhooks` | array of [`Webhook`](#webhook) | yes |  |  |

### POST /api/owner/webhooks

Create a webhook

|  |  |
|---|---|
| Who may call | browser session only, the owner |
| Errors | 400, 403, 404, 429, 503 |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |
| `events` | array of string | yes |  |  |
| `name` | string | yes | 1 to 80 characters |  |
| `url` | string | yes | 1 to 2000 characters |  |

**Reply 201**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `created_at` | string (date-time) | yes |  |  |
| `enabled` | boolean | yes |  |  |
| `events` | array of string | yes |  |  |
| `id` | string | yes |  |  |
| `name` | string | yes |  |  |
| `secret` | string | yes |  | Shown in this response only. |
| `url` | string | yes |  |  |

### GET /api/owner/webhooks/events

Events a webhook can ask for

|  |  |
|---|---|
| Who may call | browser session only, the owner |
| Errors | 404, 429, 503 |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `events` | array of string | yes |  |  |

### POST /api/owner/webhooks/{webhook_id}/delete

Delete a webhook

|  |  |
|---|---|
| Who may call | browser session only, the owner |
| Errors | 400, 403, 404, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `webhook_id` | path | string | yes |  | The webhook's id, from GET /api/owner/webhooks. |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `ok` | boolean | yes |  |  |

### GET /api/owner/webhooks/{webhook_id}/deliveries

Recent deliveries

|  |  |
|---|---|
| Who may call | browser session only, the owner |
| Errors | 400, 404, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `webhook_id` | path | string | yes |  | The webhook's id, from GET /api/owner/webhooks. |
| `limit` | query | integer | no | 1 to 1000; default `200` | Rows to return. Default 200. |
| `offset` | query | integer | no | at least 0 | Rows to skip: the next value of the previous page. |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `deliveries` | array of [`WebhookDelivery`](#webhookdelivery) | yes |  |  |
| `next` | integer or null | yes |  | Offset of the next page, or null on the last one. |
| `total` | integer | yes |  |  |

### POST /api/owner/webhooks/{webhook_id}/deliveries/{delivery_id}/resend

Send a failed delivery again

A new delivery with the same body. The failed one stays listed.

|  |  |
|---|---|
| Who may call | browser session only, the owner |
| Errors | 400, 401, 403, 404, 409, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `webhook_id` | path | string | yes |  | The webhook's id, from GET /api/owner/webhooks. |
| `delivery_id` | path | string | yes |  | The delivery's id, from GET /api/owner/webhooks/{webhook_id}/deliveries. |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |

**Reply 202**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `ok` | boolean | yes |  |  |

### POST /api/owner/webhooks/{webhook_id}/enabled

Switch a webhook on or off

|  |  |
|---|---|
| Who may call | browser session only, the owner |
| Errors | 400, 403, 404, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `webhook_id` | path | string | yes |  | The webhook's id, from GET /api/owner/webhooks. |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |
| `enabled` | boolean | yes |  |  |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `ok` | boolean | yes |  |  |

### POST /api/owner/webhooks/{webhook_id}/rename

Rename a webhook

|  |  |
|---|---|
| Who may call | browser session only, the owner |
| Errors | 400, 403, 404, 409, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `webhook_id` | path | string | yes |  | The webhook's id, from GET /api/owner/webhooks. |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |
| `expect` | string or null | no |  | The name you think it has. Answers 409 if it has another. |
| `name` | string | yes | 1 to 80 characters | 1-80 characters. |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `name` | string | yes |  |  |
| `ok` | boolean | yes |  |  |

### POST /api/owner/webhooks/{webhook_id}/restore

Undo deleting a webhook

|  |  |
|---|---|
| Who may call | browser session only, the owner |
| Errors | 400, 403, 404, 409, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `webhook_id` | path | string | yes |  | The webhook's id, from GET /api/owner/webhooks. |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |

**Reply 200**: Success

[`Webhook`](#webhook).

### POST /api/owner/webhooks/{webhook_id}/rotate-secret

Replace a webhook's signing secret

|  |  |
|---|---|
| Who may call | browser session only, the owner |
| Errors | 400, 403, 404, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `webhook_id` | path | string | yes |  | The webhook's id, from GET /api/owner/webhooks. |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `secret` | string | yes |  | Shown only here. The old one has stopped working. |

### POST /api/owner/webhooks/{webhook_id}/target

Change a webhook's address and events

|  |  |
|---|---|
| Who may call | browser session only, the owner |
| Errors | 400, 403, 404, 409, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `webhook_id` | path | string | yes |  | The webhook's id, from GET /api/owner/webhooks. |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |
| `events` | array of string | yes |  |  |
| `expect` | object or null | no |  | What you think it has now. Answers 409 if it has something else. |
| `expect.events` | array of string | yes |  |  |
| `expect.url` | string | yes |  |  |
| `url` | string | yes | 1 to 2000 characters | Checked like a new webhook's. |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `ok` | boolean | yes |  |  |

### POST /api/owner/webhooks/{webhook_id}/test

Send a test event

|  |  |
|---|---|
| Who may call | browser session only, the owner |
| Errors | 400, 403, 404, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `webhook_id` | path | string | yes |  | The webhook's id, from GET /api/owner/webhooks. |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |

**Reply 202**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `ok` | boolean | yes |  |  |

## Monitoring

| Method | Path | Summary | Who may call |
|---|---|---|---|
| GET | [`/api/api.json`](#get-apiapijson) | This document | browser session or API key, anyone signed in |
| GET | [`/api/api.md`](#get-apiapimd) | The API reference as Markdown tables for people | browser session or API key, anyone signed in |
| GET | [`/api/health`](#get-apihealth) | Is the process up | anyone |
| GET | [`/api/mcp.json`](#get-apimcpjson) | The MCP tools: every tool /mcp has, its arguments, and the route it stands for | browser session or API key, anyone signed in |
| GET | [`/api/mcp.md`](#get-apimcpmd) | The MCP tools as Markdown tables for people | browser session or API key, anyone signed in |
| GET | [`/api/ready`](#get-apiready) | Can the server do real work | anyone |
| GET | [`/mcp`](#get-mcp) | Refused: this server has no stream | anyone |
| POST | [`/mcp`](#post-mcp) | Model Context Protocol, at the key's role | API key only, anyone signed in |
| DELETE | [`/mcp`](#delete-mcp) | Refused: this server keeps no sessions | anyone |
| GET | [`/metrics`](#get-metrics) | Prometheus metrics | API key only, admins |

### GET /api/api.json

This document

|  |  |
|---|---|
| Who may call | browser session or API key, anyone signed in |
| MCP tool | None, HTTP only: The API reference itself; GET /api/mcp.json is the MCP one. |
| Errors | 401, 404, 429, 503 |

**Reply 200**: Success

An empty object.

### GET /api/api.md

The API reference as Markdown tables for people

|  |  |
|---|---|
| Who may call | browser session or API key, anyone signed in |
| MCP tool | None, HTTP only: The API reference itself, for people; GET /api/api.json is the same as JSON. |
| Errors | 401, 404, 429, 503 |

**Reply 200**: Success

Text, as `text/markdown`.

### GET /api/health

Is the process up

|  |  |
|---|---|
| Who may call | anyone |
| Errors | 429, 503 |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `ok` | boolean | yes |  |  |

### GET /api/mcp.json

The MCP tools: every tool /mcp has, its arguments, and the route it stands for

|  |  |
|---|---|
| Who may call | browser session or API key, anyone signed in |
| MCP tool | None, HTTP only: The MCP reference itself; tools/list gives the same list. |
| Errors | 401, 404, 429, 503 |

**Reply 200**: Success

An empty object.

### GET /api/mcp.md

The MCP tools as Markdown tables for people

|  |  |
|---|---|
| Who may call | browser session or API key, anyone signed in |
| MCP tool | None, HTTP only: The MCP reference itself, for people; tools/list gives the same list. |
| Errors | 401, 404, 429, 503 |

**Reply 200**: Success

Text, as `text/markdown`.

### GET /api/ready

Can the server do real work

|  |  |
|---|---|
| Who may call | anyone |
| Errors | 429, 503 |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `ok` | boolean | yes |  |  |

### GET /mcp

Refused: this server has no stream

|  |  |
|---|---|
| Who may call | anyone |
| Errors | 404, 429, 503 |

**Reply 405**: Success

### POST /mcp

Model Context Protocol, at the key's role

|  |  |
|---|---|
| Who may call | API key only, anyone signed in |
| MCP tool | None, HTTP only: The MCP endpoint itself. |
| Errors | 400, 401, 403, 404, 429, 503 |

**Request body**

An empty object.

**Reply 200**: Success

An empty object.

### DELETE /mcp

Refused: this server keeps no sessions

|  |  |
|---|---|
| Who may call | anyone |
| Errors | 404, 429, 503 |

**Reply 405**: Success

### GET /metrics

Prometheus metrics

|  |  |
|---|---|
| Who may call | API key only, admins |
| MCP tool | None, HTTP only: Scraped by Prometheus over HTTP. |
| Errors | 401, 403, 404, 429, 503 |

**Reply 200**: Success

Text, as `text/plain`.

## Chat

| Method | Path | Summary | Who may call |
|---|---|---|---|
| GET | [`/api/games/{id}/messages`](#get-apigamesidmessages) | Read a table's chat | browser session or API key, anyone signed in |
| POST | [`/api/games/{id}/messages`](#post-apigamesidmessages) | Say something | browser session or API key, anyone signed in |
| POST | [`/api/games/{id}/messages/{seq}/delete`](#post-apigamesidmessagesseqdelete) | Delete a message | browser session or API key, anyone signed in |
| POST | [`/api/games/{id}/messages/{seq}/edit`](#post-apigamesidmessagesseqedit) | Edit a message | browser session or API key, anyone signed in |

### GET /api/games/{id}/messages

Read a table's chat

The chat at a table.

|  |  |
|---|---|
| Who may call | browser session or API key, anyone signed in |
| MCP tool | [`list_messages`](mcp.md#list_messages) |
| Errors | 400, 401, 404, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `id` | path | string | yes | at least 1 characters | The table's id, from list_games. |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `messages` | array of [`GameMessage`](#gamemessage) | yes |  | At most the newest 500, oldest first. |

### POST /api/games/{id}/messages

Say something

Say something at a table. Everyone who can see the table can read it.

|  |  |
|---|---|
| Who may call | browser session or API key, anyone signed in |
| MCP tool | [`send_message`](mcp.md#send_message) |
| Errors | 400, 401, 403, 404, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `id` | path | string | yes | at least 1 characters |  |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |
| `text` | string | yes | at most 500 characters | 1 to 500 characters. |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `message` | [`GameMessage`](#gamemessage) | yes |  |  |
| `ok` | boolean | yes |  |  |

### POST /api/games/{id}/messages/{seq}/delete

Delete a message

Take back a message of your own; an admin may take back anyone's. It cannot be undone.

|  |  |
|---|---|
| Who may call | browser session or API key, anyone signed in |
| MCP tool | [`delete_message`](mcp.md#delete_message) |
| Errors | 400, 401, 403, 404, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `id` | path | string | yes | at least 1 characters |  |
| `seq` | path | integer | yes |  | The message's seq. |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `message` | [`GameMessage`](#gamemessage) | yes |  |  |
| `ok` | boolean | yes |  |  |

### POST /api/games/{id}/messages/{seq}/edit

Edit a message

Change a message of your own.

|  |  |
|---|---|
| Who may call | browser session or API key, anyone signed in |
| MCP tool | [`edit_message`](mcp.md#edit_message) |
| Errors | 400, 401, 403, 404, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `id` | path | string | yes | at least 1 characters |  |
| `seq` | path | integer | yes |  | The message's seq. |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |
| `text` | string | yes | at most 500 characters | 1 to 500 characters. |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `message` | [`GameMessage`](#gamemessage) | yes |  |  |
| `ok` | boolean | yes |  |  |

## Games

| Method | Path | Summary | Who may call |
|---|---|---|---|
| GET | [`/api/board`](#get-apiboard) | See a park's spaces | browser session or API key, anyone signed in |
| GET | [`/api/boards`](#get-apiboards) | List the parks | browser session or API key, anyone signed in |
| GET | [`/api/games`](#get-apigames) | List the tables | browser session or API key, anyone signed in |
| POST | [`/api/games`](#post-apigames) | Open a table | browser session or API key, anyone signed in |
| GET | [`/api/games/{id}`](#get-apigamesid) | See a table | browser session or API key, anyone signed in |
| POST | [`/api/games/{id}/again`](#post-apigamesidagain) | Play again | browser session or API key, anyone signed in |
| POST | [`/api/games/{id}/autoplay`](#post-apigamesidautoplay) | Turn autoplay on or off | browser session or API key, anyone signed in |
| POST | [`/api/games/{id}/back`](#post-apigamesidback) | Go back to a move | browser session or API key, anyone signed in |
| POST | [`/api/games/{id}/bots/add`](#post-apigamesidbotsadd) | Add a computer player | browser session or API key, anyone signed in |
| POST | [`/api/games/{id}/bots/remove`](#post-apigamesidbotsremove) | Remove a computer player | browser session or API key, anyone signed in |
| POST | [`/api/games/{id}/character`](#post-apigamesidcharacter) | Choose your character | browser session or API key, anyone signed in |
| POST | [`/api/games/{id}/delete`](#post-apigamesiddelete) | Delete a table | browser session or API key, anyone signed in |
| POST | [`/api/games/{id}/end`](#post-apigamesidend) | End the game | browser session or API key, anyone signed in |
| GET | [`/api/games/{id}/history`](#get-apigamesidhistory) | List a game's moves | browser session or API key, anyone signed in |
| GET | [`/api/games/{id}/history/{version}`](#get-apigamesidhistoryversion) | See an earlier board | browser session or API key, anyone signed in |
| POST | [`/api/games/{id}/join`](#post-apigamesidjoin) | Join a table | browser session or API key, anyone signed in |
| POST | [`/api/games/{id}/leave`](#post-apigamesidleave) | Leave a table | browser session or API key, anyone signed in |
| POST | [`/api/games/{id}/move`](#post-apigamesidmove) | Make a move | browser session or API key, anyone signed in |
| POST | [`/api/games/{id}/options`](#post-apigamesidoptions) | Change a table's options | browser session or API key, anyone signed in |
| POST | [`/api/games/{id}/players/remove`](#post-apigamesidplayersremove) | Remove a player | browser session or API key, anyone signed in |
| POST | [`/api/games/{id}/redo`](#post-apigamesidredo) | Redo a move | browser session or API key, anyone signed in |
| POST | [`/api/games/{id}/rename`](#post-apigamesidrename) | Rename a table | browser session or API key, anyone signed in |
| POST | [`/api/games/{id}/restart`](#post-apigamesidrestart) | Restart the game | browser session or API key, anyone signed in |
| POST | [`/api/games/{id}/restore`](#post-apigamesidrestore) | Restore a table | browser session or API key, anyone signed in |
| POST | [`/api/games/{id}/resume`](#post-apigamesidresume) | Resume the game | browser session or API key, anyone signed in |
| POST | [`/api/games/{id}/seat-bot`](#post-apigamesidseat-bot) | Hand a seat to the computer | browser session or API key, anyone signed in |
| POST | [`/api/games/{id}/seat-request`](#post-apigamesidseat-request) | Ask for a computer player's seat | browser session or API key, anyone signed in |
| POST | [`/api/games/{id}/seat-request/answer`](#post-apigamesidseat-requestanswer) | Answer a seat request | browser session or API key, anyone signed in |
| POST | [`/api/games/{id}/seat-request/cancel`](#post-apigamesidseat-requestcancel) | Stop asking for a seat | browser session or API key, anyone signed in |
| POST | [`/api/games/{id}/start`](#post-apigamesidstart) | Start the game | browser session or API key, anyone signed in |
| POST | [`/api/games/{id}/undo`](#post-apigamesidundo) | Undo a move | browser session or API key, anyone signed in |

### GET /api/board

See a park's spaces

A park: every space in walking order, with what it costs.

|  |  |
|---|---|
| Who may call | browser session or API key, anyone signed in |
| MCP tool | [`get_board`](mcp.md#get_board) |
| Errors | 400, 401, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `park` | query | [`GamePark`](#gamepark) | no | default `1990` | Which park, by its id. A table's own is in its park. |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `center` | string or null | yes |  | The address of the picture in the middle, or null for the drawn scenery. |
| `center_tall` | string or null | yes |  | The one for when the board stands on its short side, or null to use center. |
| `columns` | integer | yes |  | How many spaces its long side has, both corners counted. |
| `name` | string | yes |  |  |
| `pocket_money` | integer | yes |  | What passing the gate pays. |
| `scenery` | [`GameScenery`](#gamescenery) | yes |  |  |
| `spaces` | array of [`GameSpace`](#gamespace) | yes |  | In walking order: clockwise from the gate in the bottom right corner. |
| `start_money` | integer | yes |  |  |

### GET /api/boards

List the parks

The parks a table can be opened in, the usual one first.

|  |  |
|---|---|
| Who may call | browser session or API key, anyone signed in |
| MCP tool | [`list_boards`](mcp.md#list_boards) |
| Errors | 401, 429, 503 |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `boards` | array of [`GameBoardName`](#gameboardname) | yes |  |  |

### GET /api/games

List the tables

Every table, newest first: open ones to join, and games to watch or look back at.

|  |  |
|---|---|
| Who may call | browser session or API key, anyone signed in |
| MCP tool | [`list_games`](mcp.md#list_games) |
| Errors | 400, 401, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `limit` | query | integer | no | 1 to 1000; default `200` | Rows to return. Default 200. |
| `offset` | query | integer | no | at least 0 | Rows to skip: the next value of the previous page. |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `games` | array of [`Game`](#game) | yes |  |  |
| `next` | integer or null | yes |  |  |
| `total` | integer | yes |  |  |

### POST /api/games

Open a table

Open a table and take its first seat. You are its host.

|  |  |
|---|---|
| Who may call | browser session or API key, anyone signed in |
| MCP tool | [`create_game`](mcp.md#create_game) |
| Errors | 400, 401, 403, 429, 503 |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `ask_buy` | boolean | no | default `false` | Ask people before a stall is bought. The printed rules buy it at once. |
| `character` | string | no |  | Who you play as: snail, toad, robin, beetle, hedgehog or newt. The first one when left out. |
| `closing` | integer | no | default `100` | The park closes after this many rounds and the richest player wins: 25, 50, 100, or 0 for never. |
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |
| `max_players` | integer | no | 2 to 4; default `4` | Seats at the table, 2 to 4. |
| `name` | string | yes | at most 60 characters | The table's name, 1 to 60 characters. |
| `pace_ms` | integer | no | default `2500` | How long each move stays up before a computer player's next: 800, 1500, 2500, 4000, 6000, 10000, 15000 or 25000 milliseconds. The last three show one thing at a time. |
| `park` | [`GamePark`](#gamepark) | no | default `1990` | The park to play in; list_boards has them. |
| `practice` | boolean | no | default `false` | For trying things out: yes or no answers at this table are not kept, in the day's summary or anywhere. |
| `rules` | [`GameRules`](#gamerules) | no | default `classic` | The rules to play by. In classic (1990), shows and the puddle pay into the well, whoever lands there takes what is in it, and not being able to afford a stall ends the game. In standard (2006), that money goes to the bank, the well is a resting place, and a stall you cannot afford is left alone. |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `game` | [`Game`](#game) | no |  |  |
| `happened` | string | no |  | What a move did, in words. |
| `id` | string | no |  | The table's id. |
| `ok` | boolean | yes |  |  |
| `paused` | boolean | no |  |  |
| `rev` | integer | no |  | Goes up with every change to the table. |
| `seats` | array of [`GameSitting`](#gamesitting) | no |  | Who sits at a table that has not started. |
| `set` | any | no |  | The options that were sent, as they are now. |
| `status` | [`GameStatus`](#gamestatus) | no |  |  |
| `version` | integer | no |  | The board's version, to send with a move. |
| `view` | [`GameView`](#gameview) | no |  | The board as you see it. Not there in a lobby. |

### GET /api/games/{id}

See a table

One table with its board. view.legal says what you may do now, and view.log what happened.

|  |  |
|---|---|
| Who may call | browser session or API key, anyone signed in |
| MCP tool | [`get_game`](mcp.md#get_game) |
| Errors | 400, 401, 404, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `id` | path | string | yes | at least 1 characters |  |
| `rev` | query | integer | no |  | The rev you have. When the table has not changed since, only changed (false) comes back. |
| `since` | query | integer | no |  | The view.version you have. Only what is different since then comes back, in changes. |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `changed` | boolean | yes |  | Whether the table is newer than the rev you sent. |
| `changes` | any | no |  | With since, in place of game and view: the fields of view that are different now. players has only the players that changed, by seat, with their changed fields; stalls has the stalls that changed hands; log has the lines since then. Not there when since is no longer in the game's history. |
| `game` | [`Game`](#game) or null | yes |  |  |
| `view` | [`GameView`](#gameview) or null | yes |  | The board as you see it, or null in a lobby. |

### POST /api/games/{id}/again

Play again

Open a new table like a finished one, with its computer players. Anyone from the old game who asks after that joins the same new table.

|  |  |
|---|---|
| Who may call | browser session or API key, anyone signed in |
| MCP tool | [`play_again`](mcp.md#play_again) |
| Errors | 400, 401, 403, 404, 409, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `id` | path | string | yes | at least 1 characters | The table's id, from list_games. |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `game` | [`Game`](#game) | no |  |  |
| `happened` | string | no |  | What a move did, in words. |
| `id` | string | no |  | The table's id. |
| `ok` | boolean | yes |  |  |
| `paused` | boolean | no |  |  |
| `rev` | integer | no |  | Goes up with every change to the table. |
| `seats` | array of [`GameSitting`](#gamesitting) | no |  | Who sits at a table that has not started. |
| `set` | any | no |  | The options that were sent, as they are now. |
| `status` | [`GameStatus`](#gamestatus) | no |  |  |
| `version` | integer | no |  | The board's version, to send with a move. |
| `view` | [`GameView`](#gameview) | no |  | The board as you see it. Not there in a lobby. |

### POST /api/games/{id}/autoplay

Turn autoplay on or off

Have the computer play your seat for you, or take it back.

|  |  |
|---|---|
| Who may call | browser session or API key, anyone signed in |
| MCP tool | [`set_autoplay`](mcp.md#set_autoplay) |
| Errors | 400, 401, 403, 404, 409, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `id` | path | string | yes | at least 1 characters |  |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |
| `on` | boolean | yes |  |  |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `game` | [`Game`](#game) | no |  |  |
| `happened` | string | no |  | What a move did, in words. |
| `id` | string | no |  | The table's id. |
| `ok` | boolean | yes |  |  |
| `paused` | boolean | no |  |  |
| `rev` | integer | no |  | Goes up with every change to the table. |
| `seats` | array of [`GameSitting`](#gamesitting) | no |  | Who sits at a table that has not started. |
| `set` | any | no |  | The options that were sent, as they are now. |
| `status` | [`GameStatus`](#gamestatus) | no |  |  |
| `version` | integer | no |  | The board's version, to send with a move. |
| `view` | [`GameView`](#gameview) | no |  | The board as you see it. Not there in a lobby. |

### POST /api/games/{id}/back

Go back to a move

Put the board back as it stood after any move in the game's history, to play on from there. The computer players wait until someone moves or resumes. Whoever may undo may.

|  |  |
|---|---|
| Who may call | browser session or API key, anyone signed in |
| MCP tool | [`game_go_back`](mcp.md#game_go_back) |
| Errors | 400, 401, 403, 404, 409, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `id` | path | string | yes | at least 1 characters |  |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |
| `version` | integer | yes |  | A version from the game's history. |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `game` | [`Game`](#game) | no |  |  |
| `happened` | string | no |  | What a move did, in words. |
| `id` | string | no |  | The table's id. |
| `ok` | boolean | yes |  |  |
| `paused` | boolean | no |  |  |
| `rev` | integer | no |  | Goes up with every change to the table. |
| `seats` | array of [`GameSitting`](#gamesitting) | no |  | Who sits at a table that has not started. |
| `set` | any | no |  | The options that were sent, as they are now. |
| `status` | [`GameStatus`](#gamestatus) | no |  |  |
| `version` | integer | no |  | The board's version, to send with a move. |
| `view` | [`GameView`](#gameview) | no |  | The board as you see it. Not there in a lobby. |

### POST /api/games/{id}/bots/add

Add a computer player

Seat a computer player before the game starts. Only the host may.

|  |  |
|---|---|
| Who may call | browser session or API key, anyone signed in |
| MCP tool | [`add_bot`](mcp.md#add_bot) |
| Errors | 400, 401, 403, 404, 409, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `id` | path | string | yes | at least 1 characters |  |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |
| `level` | string | no | one of `easy`, `normal`, `hard`; default `normal` | How well it plays. The levels differ only in where a free stall goes, so the edge is small. |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `game` | [`Game`](#game) | no |  |  |
| `happened` | string | no |  | What a move did, in words. |
| `id` | string | no |  | The table's id. |
| `ok` | boolean | yes |  |  |
| `paused` | boolean | no |  |  |
| `rev` | integer | no |  | Goes up with every change to the table. |
| `seats` | array of [`GameSitting`](#gamesitting) | no |  | Who sits at a table that has not started. |
| `set` | any | no |  | The options that were sent, as they are now. |
| `status` | [`GameStatus`](#gamestatus) | no |  |  |
| `version` | integer | no |  | The board's version, to send with a move. |
| `view` | [`GameView`](#gameview) | no |  | The board as you see it. Not there in a lobby. |

### POST /api/games/{id}/bots/remove

Remove a computer player

Take a computer player's seat away before the game starts. Only the host may.

|  |  |
|---|---|
| Who may call | browser session or API key, anyone signed in |
| MCP tool | [`remove_bot`](mcp.md#remove_bot) |
| Errors | 400, 401, 403, 404, 409, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `id` | path | string | yes | at least 1 characters |  |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |
| `user_id` | integer | yes |  | The computer player's user_id, from the table's seats. |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `game` | [`Game`](#game) | no |  |  |
| `happened` | string | no |  | What a move did, in words. |
| `id` | string | no |  | The table's id. |
| `ok` | boolean | yes |  |  |
| `paused` | boolean | no |  |  |
| `rev` | integer | no |  | Goes up with every change to the table. |
| `seats` | array of [`GameSitting`](#gamesitting) | no |  | Who sits at a table that has not started. |
| `set` | any | no |  | The options that were sent, as they are now. |
| `status` | [`GameStatus`](#gamestatus) | no |  |  |
| `version` | integer | no |  | The board's version, to send with a move. |
| `view` | [`GameView`](#gameview) | no |  | The board as you see it. Not there in a lobby. |

### POST /api/games/{id}/character

Choose your character

Choose who you play as, before the game starts. No two players can be the same.

|  |  |
|---|---|
| Who may call | browser session or API key, anyone signed in |
| MCP tool | [`set_character`](mcp.md#set_character) |
| Errors | 400, 401, 403, 404, 409, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `id` | path | string | yes | at least 1 characters |  |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `character` | string | yes |  | snail, toad, robin, beetle, hedgehog or newt. |
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `game` | [`Game`](#game) | no |  |  |
| `happened` | string | no |  | What a move did, in words. |
| `id` | string | no |  | The table's id. |
| `ok` | boolean | yes |  |  |
| `paused` | boolean | no |  |  |
| `rev` | integer | no |  | Goes up with every change to the table. |
| `seats` | array of [`GameSitting`](#gamesitting) | no |  | Who sits at a table that has not started. |
| `set` | any | no |  | The options that were sent, as they are now. |
| `status` | [`GameStatus`](#gamestatus) | no |  |  |
| `version` | integer | no |  | The board's version, to send with a move. |
| `view` | [`GameView`](#gameview) | no |  | The board as you see it. Not there in a lobby. |

### POST /api/games/{id}/delete

Delete a table

Delete a table with its history and chat. restore_game puts it back within ten minutes. Only the host or an admin may.

|  |  |
|---|---|
| Who may call | browser session or API key, anyone signed in |
| MCP tool | [`delete_game`](mcp.md#delete_game) |
| Errors | 400, 401, 403, 404, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `id` | path | string | yes | at least 1 characters | The table's id, from list_games. |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `ok` | boolean | yes |  |  |

### POST /api/games/{id}/end

End the game

Stop a game with no winner. It stays, to be looked at. Only the host or an admin may.

|  |  |
|---|---|
| Who may call | browser session or API key, anyone signed in |
| MCP tool | [`end_game`](mcp.md#end_game) |
| Errors | 400, 401, 403, 404, 409, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `id` | path | string | yes | at least 1 characters | The table's id, from list_games. |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `game` | [`Game`](#game) | no |  |  |
| `happened` | string | no |  | What a move did, in words. |
| `id` | string | no |  | The table's id. |
| `ok` | boolean | yes |  |  |
| `paused` | boolean | no |  |  |
| `rev` | integer | no |  | Goes up with every change to the table. |
| `seats` | array of [`GameSitting`](#gamesitting) | no |  | Who sits at a table that has not started. |
| `set` | any | no |  | The options that were sent, as they are now. |
| `status` | [`GameStatus`](#gamestatus) | no |  |  |
| `version` | integer | no |  | The board's version, to send with a move. |
| `view` | [`GameView`](#gameview) | no |  | The board as you see it. Not there in a lobby. |

### GET /api/games/{id}/history

List a game's moves

Every move of a game, with what each one did.

|  |  |
|---|---|
| Who may call | browser session or API key, anyone signed in |
| MCP tool | [`get_game_history`](mcp.md#get_game_history) |
| Errors | 400, 401, 404, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `id` | path | string | yes | at least 1 characters | The table's id, from list_games. |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `steps` | array of [`GameStep`](#gamestep) | yes |  | Every move, oldest first. |

### GET /api/games/{id}/history/{version}

See an earlier board

The board as it stood after one move.

|  |  |
|---|---|
| Who may call | browser session or API key, anyone signed in |
| MCP tool | [`get_game_version`](mcp.md#get_game_version) |
| Errors | 400, 401, 404, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `id` | path | string | yes | at least 1 characters |  |
| `version` | path | integer | yes |  | A version from the game's history. |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `view` | [`GameView`](#gameview) | yes |  |  |

### POST /api/games/{id}/join

Join a table

Take a seat at a table that has not started.

|  |  |
|---|---|
| Who may call | browser session or API key, anyone signed in |
| MCP tool | [`join_game`](mcp.md#join_game) |
| Errors | 400, 401, 403, 404, 409, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `id` | path | string | yes | at least 1 characters |  |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `character` | string | no |  | Who you play as: snail, toad, robin, beetle, hedgehog or newt. The first free one when left out. |
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `game` | [`Game`](#game) | no |  |  |
| `happened` | string | no |  | What a move did, in words. |
| `id` | string | no |  | The table's id. |
| `ok` | boolean | yes |  |  |
| `paused` | boolean | no |  |  |
| `rev` | integer | no |  | Goes up with every change to the table. |
| `seats` | array of [`GameSitting`](#gamesitting) | no |  | Who sits at a table that has not started. |
| `set` | any | no |  | The options that were sent, as they are now. |
| `status` | [`GameStatus`](#gamestatus) | no |  |  |
| `version` | integer | no |  | The board's version, to send with a move. |
| `view` | [`GameView`](#gameview) | no |  | The board as you see it. Not there in a lobby. |

### POST /api/games/{id}/leave

Leave a table

Give up your seat at a table that has not started. The last person to leave closes it.

|  |  |
|---|---|
| Who may call | browser session or API key, anyone signed in |
| MCP tool | [`leave_game`](mcp.md#leave_game) |
| Errors | 400, 401, 403, 404, 409, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `id` | path | string | yes | at least 1 characters | The table's id, from list_games. |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `gone` | boolean | yes |  | Whether you were the last person there, so the table is gone. |
| `ok` | boolean | yes |  |  |

### POST /api/games/{id}/move

Make a move

Make your move: roll the die, say where a free stall goes, or whether you buy a stall.

|  |  |
|---|---|
| Who may call | browser session or API key, anyone signed in |
| MCP tool | [`game_move`](mcp.md#game_move) |
| Errors | 400, 401, 403, 404, 409, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `id` | path | string | yes | at least 1 characters |  |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `action` | string | yes | one of `roll`, `place`, `buy`, `pass` | roll the die, place a free stall, or buy the stall you stand on or pass. |
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |
| `space` | integer | no |  | With place: the space the free stall goes on, one of view.legal.place. |
| `version` | integer | yes |  | view.version as you last saw it. A move made against an older version is refused. |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `game` | [`Game`](#game) | no |  |  |
| `happened` | string | no |  | What a move did, in words. |
| `id` | string | no |  | The table's id. |
| `ok` | boolean | yes |  |  |
| `paused` | boolean | no |  |  |
| `rev` | integer | no |  | Goes up with every change to the table. |
| `seats` | array of [`GameSitting`](#gamesitting) | no |  | Who sits at a table that has not started. |
| `set` | any | no |  | The options that were sent, as they are now. |
| `status` | [`GameStatus`](#gamestatus) | no |  |  |
| `version` | integer | no |  | The board's version, to send with a move. |
| `view` | [`GameView`](#gameview) | no |  | The board as you see it. Not there in a lobby. |

### POST /api/games/{id}/options

Change a table's options

Change a table's options at any time; what is left out stays. Only the host or an admin may.

|  |  |
|---|---|
| Who may call | browser session or API key, anyone signed in |
| MCP tool | [`set_game_options`](mcp.md#set_game_options) |
| Errors | 400, 401, 403, 404, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `id` | path | string | yes | at least 1 characters |  |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `ask_buy` | boolean | no |  | Whether people are asked before a stall is bought. |
| `closing` | integer | no |  | Rounds until the park closes: 25, 50, 100, or 0 for never. |
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |
| `pace_ms` | integer | no |  | 800, 1500, 2500, 4000, 6000, 10000, 15000 or 25000 milliseconds before each computer move. The last three show one thing at a time. |
| `practice` | boolean | no |  | Whether it is a practice table, whose yes or no answers are not kept. |
| `undo_all` | boolean | no |  | Whether everyone seated may undo, not only the host. |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `game` | [`Game`](#game) | no |  |  |
| `happened` | string | no |  | What a move did, in words. |
| `id` | string | no |  | The table's id. |
| `ok` | boolean | yes |  |  |
| `paused` | boolean | no |  |  |
| `rev` | integer | no |  | Goes up with every change to the table. |
| `seats` | array of [`GameSitting`](#gamesitting) | no |  | Who sits at a table that has not started. |
| `set` | any | no |  | The options that were sent, as they are now. |
| `status` | [`GameStatus`](#gamestatus) | no |  |  |
| `version` | integer | no |  | The board's version, to send with a move. |
| `view` | [`GameView`](#gameview) | no |  | The board as you see it. Not there in a lobby. |

### POST /api/games/{id}/players/remove

Remove a player

Take a person's seat away before the game starts. They can join again. Only the host or an admin may.

|  |  |
|---|---|
| Who may call | browser session or API key, anyone signed in |
| MCP tool | [`remove_player`](mcp.md#remove_player) |
| Errors | 400, 401, 403, 404, 409, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `id` | path | string | yes | at least 1 characters |  |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |
| `user_id` | integer | yes |  | The person's user_id, from the table's seats. |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `game` | [`Game`](#game) | no |  |  |
| `happened` | string | no |  | What a move did, in words. |
| `id` | string | no |  | The table's id. |
| `ok` | boolean | yes |  |  |
| `paused` | boolean | no |  |  |
| `rev` | integer | no |  | Goes up with every change to the table. |
| `seats` | array of [`GameSitting`](#gamesitting) | no |  | Who sits at a table that has not started. |
| `set` | any | no |  | The options that were sent, as they are now. |
| `status` | [`GameStatus`](#gamestatus) | no |  |  |
| `version` | integer | no |  | The board's version, to send with a move. |
| `view` | [`GameView`](#gameview) | no |  | The board as you see it. Not there in a lobby. |

### POST /api/games/{id}/redo

Redo a move

Make the move the latest undo took back again, with the same roll.

|  |  |
|---|---|
| Who may call | browser session or API key, anyone signed in |
| MCP tool | [`game_redo`](mcp.md#game_redo) |
| Errors | 400, 401, 403, 404, 409, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `id` | path | string | yes | at least 1 characters | The table's id, from list_games. |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `game` | [`Game`](#game) | no |  |  |
| `happened` | string | no |  | What a move did, in words. |
| `id` | string | no |  | The table's id. |
| `ok` | boolean | yes |  |  |
| `paused` | boolean | no |  |  |
| `rev` | integer | no |  | Goes up with every change to the table. |
| `seats` | array of [`GameSitting`](#gamesitting) | no |  | Who sits at a table that has not started. |
| `set` | any | no |  | The options that were sent, as they are now. |
| `status` | [`GameStatus`](#gamestatus) | no |  |  |
| `version` | integer | no |  | The board's version, to send with a move. |
| `view` | [`GameView`](#gameview) | no |  | The board as you see it. Not there in a lobby. |

### POST /api/games/{id}/rename

Rename a table

Give a table a new name. Only the host or an admin may.

|  |  |
|---|---|
| Who may call | browser session or API key, anyone signed in |
| MCP tool | [`rename_game`](mcp.md#rename_game) |
| Errors | 400, 401, 403, 404, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `id` | path | string | yes | at least 1 characters |  |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |
| `name` | string | yes | at most 60 characters | The new name, 1 to 60 characters. |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `game` | [`Game`](#game) | no |  |  |
| `happened` | string | no |  | What a move did, in words. |
| `id` | string | no |  | The table's id. |
| `ok` | boolean | yes |  |  |
| `paused` | boolean | no |  |  |
| `rev` | integer | no |  | Goes up with every change to the table. |
| `seats` | array of [`GameSitting`](#gamesitting) | no |  | Who sits at a table that has not started. |
| `set` | any | no |  | The options that were sent, as they are now. |
| `status` | [`GameStatus`](#gamestatus) | no |  |  |
| `version` | integer | no |  | The board's version, to send with a move. |
| `view` | [`GameView`](#gameview) | no |  | The board as you see it. Not there in a lobby. |

### POST /api/games/{id}/restart

Restart the game

Start a game over at the same table: same players and settings, everyone's money and stalls back to the start. A finished game can be restarted too. game_undo brings the old game back. Only the host or an admin may.

|  |  |
|---|---|
| Who may call | browser session or API key, anyone signed in |
| MCP tool | [`restart_game`](mcp.md#restart_game) |
| Errors | 400, 401, 403, 404, 409, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `id` | path | string | yes | at least 1 characters | The table's id, from list_games. |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `game` | [`Game`](#game) | no |  |  |
| `happened` | string | no |  | What a move did, in words. |
| `id` | string | no |  | The table's id. |
| `ok` | boolean | yes |  |  |
| `paused` | boolean | no |  |  |
| `rev` | integer | no |  | Goes up with every change to the table. |
| `seats` | array of [`GameSitting`](#gamesitting) | no |  | Who sits at a table that has not started. |
| `set` | any | no |  | The options that were sent, as they are now. |
| `status` | [`GameStatus`](#gamestatus) | no |  |  |
| `version` | integer | no |  | The board's version, to send with a move. |
| `view` | [`GameView`](#gameview) | no |  | The board as you see it. Not there in a lobby. |

### POST /api/games/{id}/restore

Restore a table

Put back a table deleted in the last ten minutes.

|  |  |
|---|---|
| Who may call | browser session or API key, anyone signed in |
| MCP tool | [`restore_game`](mcp.md#restore_game) |
| Errors | 400, 401, 403, 404, 409, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `id` | path | string | yes | at least 1 characters | The table's id, from list_games. |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `game` | [`Game`](#game) | no |  |  |
| `happened` | string | no |  | What a move did, in words. |
| `id` | string | no |  | The table's id. |
| `ok` | boolean | yes |  |  |
| `paused` | boolean | no |  |  |
| `rev` | integer | no |  | Goes up with every change to the table. |
| `seats` | array of [`GameSitting`](#gamesitting) | no |  | Who sits at a table that has not started. |
| `set` | any | no |  | The options that were sent, as they are now. |
| `status` | [`GameStatus`](#gamestatus) | no |  |  |
| `version` | integer | no |  | The board's version, to send with a move. |
| `view` | [`GameView`](#gameview) | no |  | The board as you see it. Not there in a lobby. |

### POST /api/games/{id}/resume

Resume the game

Let the game go on after an undo or a pause. Anyone seated may.

|  |  |
|---|---|
| Who may call | browser session or API key, anyone signed in |
| MCP tool | [`resume_game`](mcp.md#resume_game) |
| Errors | 400, 401, 403, 404, 409, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `id` | path | string | yes | at least 1 characters | The table's id, from list_games. |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `game` | [`Game`](#game) | no |  |  |
| `happened` | string | no |  | What a move did, in words. |
| `id` | string | no |  | The table's id. |
| `ok` | boolean | yes |  |  |
| `paused` | boolean | no |  |  |
| `rev` | integer | no |  | Goes up with every change to the table. |
| `seats` | array of [`GameSitting`](#gamesitting) | no |  | Who sits at a table that has not started. |
| `set` | any | no |  | The options that were sent, as they are now. |
| `status` | [`GameStatus`](#gamestatus) | no |  |  |
| `version` | integer | no |  | The board's version, to send with a move. |
| `view` | [`GameView`](#gameview) | no |  | The board as you see it. Not there in a lobby. |

### POST /api/games/{id}/seat-bot

Hand a seat to the computer

Hand the seat of someone who has gone away to a computer player, or give it back. Only the host or an admin may.

|  |  |
|---|---|
| Who may call | browser session or API key, anyone signed in |
| MCP tool | [`set_seat_bot`](mcp.md#set_seat_bot) |
| Errors | 400, 401, 403, 404, 409, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `id` | path | string | yes | at least 1 characters |  |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `bot` | boolean | yes |  | true hands the seat to a computer player, false gives it back to its person. |
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |
| `seat` | integer | yes |  | The seat, counted from 0. |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `game` | [`Game`](#game) | no |  |  |
| `happened` | string | no |  | What a move did, in words. |
| `id` | string | no |  | The table's id. |
| `ok` | boolean | yes |  |  |
| `paused` | boolean | no |  |  |
| `rev` | integer | no |  | Goes up with every change to the table. |
| `seats` | array of [`GameSitting`](#gamesitting) | no |  | Who sits at a table that has not started. |
| `set` | any | no |  | The options that were sent, as they are now. |
| `status` | [`GameStatus`](#gamestatus) | no |  |  |
| `version` | integer | no |  | The board's version, to send with a move. |
| `view` | [`GameView`](#gameview) | no |  | The board as you see it. Not there in a lobby. |

### POST /api/games/{id}/seat-request

Ask for a computer player's seat

Ask to play on for a computer player in a game that has started. It keeps playing until the host answers; the host gets the seat at once.

|  |  |
|---|---|
| Who may call | browser session or API key, anyone signed in |
| MCP tool | [`request_seat`](mcp.md#request_seat) |
| Errors | 400, 401, 403, 404, 409, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `id` | path | string | yes | at least 1 characters |  |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |
| `seat` | integer | yes |  | The computer player's seat, counted from 0. |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `game` | [`Game`](#game) | no |  |  |
| `happened` | string | no |  | What a move did, in words. |
| `id` | string | no |  | The table's id. |
| `ok` | boolean | yes |  |  |
| `paused` | boolean | no |  |  |
| `rev` | integer | no |  | Goes up with every change to the table. |
| `seats` | array of [`GameSitting`](#gamesitting) | no |  | Who sits at a table that has not started. |
| `set` | any | no |  | The options that were sent, as they are now. |
| `status` | [`GameStatus`](#gamestatus) | no |  |  |
| `version` | integer | no |  | The board's version, to send with a move. |
| `view` | [`GameView`](#gameview) | no |  | The board as you see it. Not there in a lobby. |

### POST /api/games/{id}/seat-request/answer

Answer a seat request

Answer someone who asked for a computer player's seat. Only the host or an admin may.

|  |  |
|---|---|
| Who may call | browser session or API key, anyone signed in |
| MCP tool | [`answer_seat_request`](mcp.md#answer_seat_request) |
| Errors | 400, 401, 403, 404, 409, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `id` | path | string | yes | at least 1 characters |  |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `accept` | boolean | yes |  | true gives them the seat, false turns them down. |
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |
| `user_id` | integer | yes |  | Who asked, from the table's requests. |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `game` | [`Game`](#game) | no |  |  |
| `happened` | string | no |  | What a move did, in words. |
| `id` | string | no |  | The table's id. |
| `ok` | boolean | yes |  |  |
| `paused` | boolean | no |  |  |
| `rev` | integer | no |  | Goes up with every change to the table. |
| `seats` | array of [`GameSitting`](#gamesitting) | no |  | Who sits at a table that has not started. |
| `set` | any | no |  | The options that were sent, as they are now. |
| `status` | [`GameStatus`](#gamestatus) | no |  |  |
| `version` | integer | no |  | The board's version, to send with a move. |
| `view` | [`GameView`](#gameview) | no |  | The board as you see it. Not there in a lobby. |

### POST /api/games/{id}/seat-request/cancel

Stop asking for a seat

Take back your request for a computer player's seat.

|  |  |
|---|---|
| Who may call | browser session or API key, anyone signed in |
| MCP tool | [`cancel_seat_request`](mcp.md#cancel_seat_request) |
| Errors | 400, 401, 403, 404, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `id` | path | string | yes | at least 1 characters | The table's id, from list_games. |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `game` | [`Game`](#game) | no |  |  |
| `happened` | string | no |  | What a move did, in words. |
| `id` | string | no |  | The table's id. |
| `ok` | boolean | yes |  |  |
| `paused` | boolean | no |  |  |
| `rev` | integer | no |  | Goes up with every change to the table. |
| `seats` | array of [`GameSitting`](#gamesitting) | no |  | Who sits at a table that has not started. |
| `set` | any | no |  | The options that were sent, as they are now. |
| `status` | [`GameStatus`](#gamestatus) | no |  |  |
| `version` | integer | no |  | The board's version, to send with a move. |
| `view` | [`GameView`](#gameview) | no |  | The board as you see it. Not there in a lobby. |

### POST /api/games/{id}/start

Start the game

Start the game with the players seated now. Only the host may.

|  |  |
|---|---|
| Who may call | browser session or API key, anyone signed in |
| MCP tool | [`start_game`](mcp.md#start_game) |
| Errors | 400, 401, 403, 404, 409, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `id` | path | string | yes | at least 1 characters | The table's id, from list_games. |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `game` | [`Game`](#game) | no |  |  |
| `happened` | string | no |  | What a move did, in words. |
| `id` | string | no |  | The table's id. |
| `ok` | boolean | yes |  |  |
| `paused` | boolean | no |  |  |
| `rev` | integer | no |  | Goes up with every change to the table. |
| `seats` | array of [`GameSitting`](#gamesitting) | no |  | Who sits at a table that has not started. |
| `set` | any | no |  | The options that were sent, as they are now. |
| `status` | [`GameStatus`](#gamestatus) | no |  |  |
| `version` | integer | no |  | The board's version, to send with a move. |
| `view` | [`GameView`](#gameview) | no |  | The board as you see it. Not there in a lobby. |

### POST /api/games/{id}/undo

Undo a move

Take back the latest move, whoever made it. The computer players wait until someone moves or resumes. The host may, and everyone seated when the host has allowed it.

|  |  |
|---|---|
| Who may call | browser session or API key, anyone signed in |
| MCP tool | [`game_undo`](mcp.md#game_undo) |
| Errors | 400, 401, 403, 404, 409, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `id` | path | string | yes | at least 1 characters | The table's id, from list_games. |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `game` | [`Game`](#game) | no |  |  |
| `happened` | string | no |  | What a move did, in words. |
| `id` | string | no |  | The table's id. |
| `ok` | boolean | yes |  |  |
| `paused` | boolean | no |  |  |
| `rev` | integer | no |  | Goes up with every change to the table. |
| `seats` | array of [`GameSitting`](#gamesitting) | no |  | Who sits at a table that has not started. |
| `set` | any | no |  | The options that were sent, as they are now. |
| `status` | [`GameStatus`](#gamestatus) | no |  |  |
| `version` | integer | no |  | The board's version, to send with a move. |
| `view` | [`GameView`](#gameview) | no |  | The board as you see it. Not there in a lobby. |

## Instances

| Method | Path | Summary | Who may call |
|---|---|---|---|
| POST | [`/api/owner/control`](#post-apiownercontrol) | Go back to the Instances screen | browser session only, the owner |
| GET | [`/api/owner/instances`](#get-apiownerinstances) | Every instance | browser session or API key, admins |
| POST | [`/api/owner/instances`](#post-apiownerinstances) | Create an instance | browser session or API key, admins |
| POST | [`/api/owner/instances/legacy-credentials/end`](#post-apiownerinstanceslegacy-credentialsend) | Stop credentials from before instances working | browser session only, the owner |
| GET | [`/api/owner/instances/{iid}/accounts`](#get-apiownerinstancesiidaccounts) | An instance's accounts | browser session only, the owner |
| POST | [`/api/owner/instances/{iid}/admins`](#post-apiownerinstancesiidadmins) | Appoint or remove an instance admin | browser session or API key, admins |
| POST | [`/api/owner/instances/{iid}/archive`](#post-apiownerinstancesiidarchive) | Archive an instance | browser session only, the owner |
| POST | [`/api/owner/instances/{iid}/auth-overrides`](#post-apiownerinstancesiidauth-overrides) | Tighten sign-in for one instance | browser session only, the owner |
| POST | [`/api/owner/instances/{iid}/enter`](#post-apiownerinstancesiidenter) | Go into an instance as its owner | browser session only, the owner |
| POST | [`/api/owner/instances/{iid}/export`](#post-apiownerinstancesiidexport) | Download one instance | browser session only, the owner |
| POST | [`/api/owner/instances/{iid}/limits`](#post-apiownerinstancesiidlimits) | Set an instance's limits | browser session only, the owner |
| POST | [`/api/owner/instances/{iid}/rename`](#post-apiownerinstancesiidrename) | Rename an instance | browser session or API key, admins |
| POST | [`/api/owner/instances/{iid}/restore`](#post-apiownerinstancesiidrestore) | Bring an archived instance back | browser session only, the owner |
| POST | [`/api/owner/instances/{iid}/users/{user_id}/move`](#post-apiownerinstancesiidusersuser_idmove) | Move an account to another instance | browser session or API key, admins |
| GET | [`/api/owner/storage`](#get-apiownerstorage) | The disk, and each instance's share | browser session only, the owner |

### POST /api/owner/control

Go back to the Instances screen

|  |  |
|---|---|
| Who may call | browser session only, the owner |
| Errors | 400, 403, 404, 429, 503 |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `expires_at` | string (date-time) or null | yes |  | null when it never expires. |
| `expires_in_seconds` | integer | yes |  | 0 when it never expires. |
| `login_path` | string | yes |  | Path of the login link. A credential: treat it like a password. |
| `max_uses` | integer | yes |  | 0 when unlimited. |
| `unlimited` | boolean | yes |  |  |

### GET /api/owner/instances

Every instance

Every instance, for the owner's session in control, or a service account's admin key in control (ProjectPortal's).

|  |  |
|---|---|
| Who may call | browser session or API key, admins |
| MCP tool | None, HTTP only: For ProjectPortal's control key, which calls the HTTP API; an MCP connection works inside one instance. |
| Errors | 401, 403, 404, 429, 503 |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `instances` | array of [`Instance`](#instance) | yes |  |  |
| `legacy_credentials` | boolean | yes |  | Links, keys and browsers from before instances still work in the instance they were moved into. |
| `legacy_instance` | string | no |  | The instance they work in. |
| `legacy_used_30d` | integer or null | no |  | How many of them were used in the last 30 days: sessions, keys and links, each counted once. Only while they still work. |

### POST /api/owner/instances

Create an instance

Makes an instance and its first instance admin, and answers that admin's one-use login link. For the owner's session in control, or a service account's admin key in control (ProjectPortal's); a key also gets portal_key, an admin key for a service account of the same name inside the new instance, lasting as long as the calling key.

|  |  |
|---|---|
| Who may call | browser session or API key, admins |
| MCP tool | None, HTTP only: For ProjectPortal's control key, which calls the HTTP API; an MCP connection works inside one instance. |
| Errors | 400, 401, 403, 404, 429, 503 |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `admin_name` | string | no | at most 80 characters | Name of its first instance admin. Defaults to Instance admin. |
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |
| `name` | string | yes | 1 to 80 characters | The instance's name. Only the owner sees it. |

**Reply 201**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `admin_user_id` | integer | yes |  |  |
| `expires_at` | string (date-time) or null | yes |  | null when it never expires. |
| `expires_in_seconds` | integer | yes |  | 0 when it never expires. |
| `iid` | string | yes |  |  |
| `login_path` | string | yes |  | Path of the login link. A credential: treat it like a password. |
| `max_uses` | integer | yes |  | 0 when unlimited. |
| `portal_key` | [`NewAPIKey`](#newapikey) or null | no |  | Only when a control key made the instance: an admin key, shown only now, for a service account of the same name inside it. |
| `unlimited` | boolean | yes |  |  |

### POST /api/owner/instances/legacy-credentials/end

Stop credentials from before instances working

|  |  |
|---|---|
| Who may call | browser session only, the owner |
| Errors | 400, 403, 404, 429, 503 |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `ok` | boolean | yes |  |  |

### GET /api/owner/instances/{iid}/accounts

An instance's accounts

|  |  |
|---|---|
| Who may call | browser session only, the owner |
| Errors | 400, 404, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `iid` | path | string | yes |  | The instance's id. |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `users` | array of [`User`](#user) | yes |  |  |

### POST /api/owner/instances/{iid}/admins

Appoint or remove an instance admin

Makes an account of an instance its instance admin (on: true), or an admin again (on: false). For the owner's session in control, or a service account's admin key in control (ProjectPortal's).

|  |  |
|---|---|
| Who may call | browser session or API key, admins |
| MCP tool | None, HTTP only: For ProjectPortal's control key, which calls the HTTP API; an MCP connection works inside one instance. |
| Errors | 400, 401, 403, 404, 409, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `iid` | path | string | yes |  | The instance's id. |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |
| `on` | boolean | yes |  | true makes the account an instance admin; false makes it an admin. |
| `user_id` | integer | yes | at least 1 |  |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `ok` | boolean | yes |  |  |

### POST /api/owner/instances/{iid}/archive

Archive an instance

|  |  |
|---|---|
| Who may call | browser session only, the owner |
| Errors | 400, 403, 404, 410, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `iid` | path | string | yes |  | The instance's id. |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `ok` | boolean | yes |  |  |

### POST /api/owner/instances/{iid}/auth-overrides

Tighten sign-in for one instance

|  |  |
|---|---|
| Who may call | browser session only, the owner |
| Errors | 400, 403, 404, 410, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `iid` | path | string | yes |  | The instance's id. |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `api_keys_off` | boolean | no |  |  |
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |
| `invite_links_off` | boolean | no |  |  |
| `passwords_off` | boolean | no |  |  |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `ok` | boolean | yes |  |  |

### POST /api/owner/instances/{iid}/enter

Go into an instance as its owner

|  |  |
|---|---|
| Who may call | browser session only, the owner |
| Errors | 400, 403, 404, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `iid` | path | string | yes |  | The instance's id. |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `expires_at` | string (date-time) or null | yes |  | null when it never expires. |
| `expires_in_seconds` | integer | yes |  | 0 when it never expires. |
| `login_path` | string | yes |  | Path of the login link. A credential: treat it like a password. |
| `max_uses` | integer | yes |  | 0 when unlimited. |
| `unlimited` | boolean | yes |  |  |

### POST /api/owner/instances/{iid}/export

Download one instance

|  |  |
|---|---|
| Who may call | browser session only, the owner |
| Errors | 400, 403, 404, 410, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `iid` | path | string | yes |  | The instance's id. |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |
| `include_key` | boolean | no |  | Put the instance's own key in the file, so it opens without this container. Never secret.key. |

**Reply 200**: Success

Text, as `application/gzip`.

### POST /api/owner/instances/{iid}/limits

Set an instance's limits

|  |  |
|---|---|
| Who may call | browser session only, the owner |
| Errors | 400, 403, 404, 410, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `iid` | path | string | yes |  | The instance's id. |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |
| `max_accounts` | integer | yes | at least 0 | Accounts allowed. 0 uses the server's default. |
| `requests_per_minute` | integer | yes | at least 0 | Requests per minute. 0 uses the server's default. |
| `storage_bytes` | integer | yes | at least 0 | File bytes allowed. 0 uses the server's default. |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `ok` | boolean | yes |  |  |

### POST /api/owner/instances/{iid}/rename

Rename an instance

Renames an instance. For the owner's session in control, or a service account's admin key in control (ProjectPortal's).

|  |  |
|---|---|
| Who may call | browser session or API key, admins |
| MCP tool | None, HTTP only: For ProjectPortal's control key, which calls the HTTP API; an MCP connection works inside one instance. |
| Errors | 400, 401, 403, 404, 410, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `iid` | path | string | yes |  | The instance's id. |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |
| `name` | string | yes | 1 to 80 characters |  |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `ok` | boolean | yes |  |  |

### POST /api/owner/instances/{iid}/restore

Bring an archived instance back

|  |  |
|---|---|
| Who may call | browser session only, the owner |
| Errors | 400, 403, 404, 409, 410, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `iid` | path | string | yes |  | The instance's id. |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `ok` | boolean | yes |  |  |

### POST /api/owner/instances/{iid}/users/{user_id}/move

Move an account to another instance

Moves one account of instance iid, with everything it made, into instance to_iid of this container, in one step: the export and import of an account's data, inside the server, with no size cap. Records get new ids, names clash by on_name_clash, files are sealed again under the target's keys. Without into_user_id the move creates the receiving account; unless keep_source, the source account is deleted once the move has committed. 404 for an instance or account that is not there; 400 when to_iid is iid; 503 instance_offline, 410 instance_purged or 409 for an archived instance; 409 owner_seat for an owner seat, 409 for a service account, 409 instance_full past the target's max_accounts, 409 for a username the target already has; 413 instance_quota past its storage. For the owner's session in control, or a service account's admin key in control (ProjectPortal's).

|  |  |
|---|---|
| Who may call | browser session or API key, admins |
| MCP tool | None, HTTP only: For ProjectPortal's control key, which calls the HTTP API; an MCP connection works inside one instance. |
| Errors | 400, 401, 403, 404, 409, 410, 413, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `iid` | path | string | yes |  | The instance's id. |
| `user_id` | path | integer | yes | at least 1 | The account to move, in instance iid. |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |
| `dry_run` | boolean | no |  | true runs the whole move and keeps nothing: nothing is created, imported or deleted. |
| `into_user_id` | integer | no |  | An account of to_iid to merge into. Left out, the move creates one with the source's display name, role, expiry and username. |
| `keep_source` | boolean | no |  | true leaves the source account where it is; by default it is deleted once the move has committed. |
| `on_name_clash` | string | no |  | A record whose name the receiving account already has: suffix (the default), merge or skip, as the import's. |
| `to_iid` | string | yes |  | The instance it moves to, another of this container's. |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `created` | boolean | yes |  | true when the move made the receiving account (or would have, on a dry run). |
| `dry_run` | boolean | yes |  |  |
| `not_transferred` | array of [`UserDataNotCopied`](#userdatanotcopied) | yes |  | The kinds of record that did not move, and why. |
| `parts` | array of [`TransferPart`](#transferpart) | yes |  | What each part imported, in the order the app registered them. |
| `source_deleted` | boolean | yes |  | false with keep_source, on a dry run, or when the delete after the move failed: then the account is in both instances until it is deleted. |
| `user_id` | integer | yes |  | The receiving account in to_iid; 0 on a dry run that would have created one. |

### GET /api/owner/storage

The disk, and each instance's share

|  |  |
|---|---|
| Who may call | browser session only, the owner |
| Errors | 404, 429, 503 |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `disk_free_bytes` | integer | no |  | Left out where the system will not say. |
| `disk_total_bytes` | integer | no |  | Left out where the system will not say. |
| `instances` | array of object | yes |  |  |
| `instances[].bytes` | integer | yes |  | Everything in the instance's folder: database, files and log. |
| `instances[].iid` | string | yes |  |  |

## Live calls

| Method | Path | Summary | Who may call |
|---|---|---|---|
| GET | [`/api/calls`](#get-apicalls) | See your call settings | browser session only, anyone signed in |
| POST | [`/api/calls`](#post-apicalls) | Change your call settings | browser session only, anyone signed in |
| GET | [`/api/calls/clips`](#get-apicallsclips) | List your clips | browser session only, anyone signed in |
| GET | [`/api/calls/clips/{clip_id}/audio.wav`](#get-apicallsclipsclip_idaudiowav) | Hear a clip | browser session only, anyone signed in |
| POST | [`/api/calls/clips/{clip_id}/delete`](#post-apicallsclipsclip_iddelete) | Delete a clip | browser session only, anyone signed in |
| POST | [`/api/calls/clips/{clip_id}/mark`](#post-apicallsclipsclip_idmark) | Mark a clip | browser session only, anyone signed in |
| POST | [`/api/calls/keys`](#post-apicallskeys) | Set a provider's key | browser session only, the owner |
| POST | [`/api/calls/try`](#post-apicallstry) | Hear the voice for calls | browser session only, anyone signed in |
| GET | [`/api/calls/voices`](#get-apicallsvoices) | List the voices for calls | browser session only, anyone signed in |
| POST | [`/api/games/{id}/call`](#post-apigamesidcall) | Start a live call | browser session only, anyone signed in |
| POST | [`/api/games/{id}/clip`](#post-apigamesidclip) | Listen for a hidden answer | browser session only, anyone signed in |

### GET /api/calls

See your call settings

Your live call settings, and which providers are ready.

|  |  |
|---|---|
| Who may call | browser session only, anyone signed in |
| Errors | 401, 403, 429, 503 |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `filter` | [`CallFilter`](#callfilter) | yes |  |  |
| `gemini` | [`CallGeminiVoice`](#callgeminivoice) | yes |  |  |
| `keep_clips` | boolean | yes |  | Whether clips are kept for a helper to mark. Unmarked ones go after 30 days. |
| `max_minutes` | integer | yes |  | A call ends by itself after this long. |
| `may_set_keys` | boolean | yes |  | Whether you may set the keys: only the owner. |
| `ok` | boolean | yes |  |  |
| `openai` | [`CallOpenAiVoice`](#callopenaivoice) | yes |  |  |
| `provider` | [`CallProvider`](#callprovider) | yes |  |  |
| `ready` | [`CallReady`](#callready) | yes |  |  |

### POST /api/calls

Change your call settings

Change your live call settings; what is left out stays. A new filter works at once, also during a call. A new voice and its options start with the next call.

|  |  |
|---|---|
| Who may call | browser session only, anyone signed in |
| Errors | 400, 401, 403, 429, 503 |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |
| `filter` | [`CallFilter`](#callfilter) | no |  |  |
| `gemini` | [`CallGeminiVoice`](#callgeminivoice) | no |  | How a Gemini call sounds, all of it. |
| `keep_clips` | boolean | no |  |  |
| `max_minutes` | integer | no | 5 to 120 |  |
| `openai` | [`CallOpenAiVoice`](#callopenaivoice) | no |  | How an OpenAI call sounds, all of it. |
| `provider` | [`CallProvider`](#callprovider) | no |  |  |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `filter` | [`CallFilter`](#callfilter) | yes |  |  |
| `gemini` | [`CallGeminiVoice`](#callgeminivoice) | yes |  |  |
| `keep_clips` | boolean | yes |  | Whether clips are kept for a helper to mark. Unmarked ones go after 30 days. |
| `max_minutes` | integer | yes |  | A call ends by itself after this long. |
| `may_set_keys` | boolean | yes |  | Whether you may set the keys: only the owner. |
| `ok` | boolean | yes |  |  |
| `openai` | [`CallOpenAiVoice`](#callopenaivoice) | yes |  |  |
| `provider` | [`CallProvider`](#callprovider) | yes |  |  |
| `ready` | [`CallReady`](#callready) | yes |  |  |

### GET /api/calls/clips

List your clips

What was heard in your calls, for a helper to mark.

|  |  |
|---|---|
| Who may call | browser session only, anyone signed in |
| Errors | 401, 403, 429, 503 |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `clips` | array of [`CallClip`](#callclip) | yes |  | The newest 100, newest first. |
| `ok` | boolean | yes |  |  |
| `score` | [`CallScore`](#callscore) | yes |  |  |

### GET /api/calls/clips/{clip_id}/audio.wav

Hear a clip

|  |  |
|---|---|
| Who may call | browser session only, anyone signed in |
| Errors | 400, 401, 403, 404, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `clip_id` | path | integer | yes | at least 1 |  |

**Reply 200**: Mono, 16 bits, 16000 samples a second

Text, as `audio/wav`.

### POST /api/calls/clips/{clip_id}/delete

Delete a clip

Delete a clip now. It cannot be brought back.

|  |  |
|---|---|
| Who may call | browser session only, anyone signed in |
| Errors | 400, 401, 403, 404, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `clip_id` | path | integer | yes | at least 1 |  |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `ok` | boolean | yes |  |  |

### POST /api/calls/clips/{clip_id}/mark

Mark a clip

Say what a clip was. A marked clip is kept, and is used as an example when the next ones are listened to. It changes nothing in a game.

|  |  |
|---|---|
| Who may call | browser session only, anyone signed in |
| Errors | 400, 401, 403, 404, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `clip_id` | path | integer | yes | at least 1 |  |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |
| `mark` | [`CallVerdict`](#callverdict) or null | yes |  | What it was, or null to take the mark away. |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `ok` | boolean | yes |  |  |

### POST /api/calls/keys

Set a provider's key

Set or remove a provider's key. The provider is asked whether it knows a new one. Every account of this instance can then make calls with it.

|  |  |
|---|---|
| Who may call | browser session only, the owner |
| Errors | 400, 403, 404, 429, 503 |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |
| `key` | string | yes | at most 500 characters | The provider's API key, or empty to remove the one that is there. It is never shown again. |
| `provider` | [`CallProvider`](#callprovider) | yes |  |  |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `checked` | boolean | yes |  | Whether the provider said that it knows the key. false when it could not be asked. |
| `ok` | boolean | yes |  |  |
| `ready` | [`CallReady`](#callready) | yes |  |  |

### POST /api/calls/try

Hear the voice for calls

Start a very short call that only says a line, to hear the voice in your settings. It has nothing to do with a game. The page ends it.

|  |  |
|---|---|
| Who may call | browser session only, anyone signed in |
| Errors | 400, 401, 403, 409, 429, 503 |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |
| `sdp` | string | yes |  | The browser's WebRTC offer. |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `ok` | boolean | yes |  |  |
| `provider` | [`CallProvider`](#callprovider) | yes |  |  |
| `sdp` | string | yes |  | The provider's WebRTC answer. |
| `usual_voice` | boolean | yes |  | true when the provider did not take the voice or an option, so the call has the usual ones. |

### GET /api/calls/voices

List the voices for calls

The voices a provider has for live calls. Gemini's come from Google, the English ones, and need its key; without it only the best known are listed.

|  |  |
|---|---|
| Who may call | browser session only, anyone signed in |
| Errors | 400, 401, 403, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `provider` | query | [`CallProvider`](#callprovider) | no |  | Left out: the one in your settings. |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `complete` | boolean | yes |  | Whether these are all of them. false when the provider has more and could not be asked. |
| `ok` | boolean | yes |  |  |
| `voices` | array of [`CallVoice`](#callvoice) | yes |  |  |

### POST /api/games/{id}/call

Start a live call

Start a live call for your seat at a table, with the provider in your settings. The sound goes between the browser and the provider; the key stays here.

|  |  |
|---|---|
| Who may call | browser session only, anyone signed in |
| Errors | 400, 401, 403, 404, 409, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `id` | path | string | yes | at least 1 characters |  |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |
| `sdp` | string | yes |  | The browser's WebRTC offer. |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `ok` | boolean | yes |  |  |
| `provider` | [`CallProvider`](#callprovider) | yes |  |  |
| `sdp` | string | yes |  | The provider's WebRTC answer. |
| `usual_voice` | boolean | yes |  | true when the provider did not take the voice or an option, so the call has the usual ones. |

### POST /api/games/{id}/clip

Listen for a hidden answer

Listen for an answer in what the player said, all of it, with nothing filtered out. The body is a WAV file: mono, 16 bits, 16000 samples a second, at most 12 seconds. It changes nothing in the game. The csrf token goes in the X-CSRF-Token header.

|  |  |
|---|---|
| Who may call | browser session only, anyone signed in |
| Errors | 400, 401, 403, 404, 409, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `id` | path | string | yes | at least 1 characters |  |
| `version` | query | integer | no |  | The version of the question it came after. |
| `move` | query | string | no |  |  |
| `early` | query | boolean | no |  | Whether it began before the question was over. |
| `X-CSRF-Token` | header | string | no |  | From GET /api/me. Browser sessions only. |

**Request body**

Raw bytes, as `application/octet-stream`.

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `heard` | string | yes |  | The words heard, or empty. |
| `ok` | boolean | yes |  |  |
| `verdict` | [`CallVerdict`](#callverdict) or null | yes |  | What it holds, or null when nobody could listen. |

## Messages

| Method | Path | Summary | Who may call |
|---|---|---|---|
| GET | [`/api/conversations`](#get-apiconversations) | List your conversations | browser session or API key, anyone signed in |
| GET | [`/api/conversations/{user_id}`](#get-apiconversationsuser_id) | Read a conversation | browser session or API key, anyone signed in |
| POST | [`/api/conversations/{user_id}/messages`](#post-apiconversationsuser_idmessages) | Send a direct message | browser session or API key, anyone signed in |
| POST | [`/api/conversations/{user_id}/messages/{seq}/delete`](#post-apiconversationsuser_idmessagesseqdelete) | Delete a direct message | browser session or API key, anyone signed in |
| POST | [`/api/conversations/{user_id}/messages/{seq}/edit`](#post-apiconversationsuser_idmessagesseqedit) | Edit a direct message | browser session or API key, anyone signed in |
| POST | [`/api/conversations/{user_id}/read`](#post-apiconversationsuser_idread) | Mark a conversation read | browser session or API key, anyone signed in |
| GET | [`/api/people`](#get-apipeople) | List the people here | browser session or API key, anyone signed in |
| GET | [`/api/people/{user_id}/avatar.png`](#get-apipeopleuser_idavatarpng) | Someone's avatar picture | browser session or API key, anyone signed in |

### GET /api/conversations

List your conversations

Your direct messages: who with, the newest message and how many you have not read.

|  |  |
|---|---|
| Who may call | browser session or API key, anyone signed in |
| MCP tool | [`list_conversations`](mcp.md#list_conversations) |
| Errors | 401, 429, 503 |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `conversations` | array of [`Conversation`](#conversation) | yes |  | The one with the newest message first. |
| `unread` | integer | yes |  | Unread messages in all of them. |

### GET /api/conversations/{user_id}

Read a conversation

Your messages with one person. Only the two of you can read them. Reading them here does not mark them read: mark_conversation_read does.

|  |  |
|---|---|
| Who may call | browser session or API key, anyone signed in |
| MCP tool | [`get_conversation`](mcp.md#get_conversation) |
| Errors | 400, 401, 404, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `user_id` | path | integer | yes | at least 1 | The other person's id, from list_people. |
| `before` | query | integer | no | at least 1 | Only messages before this seq: the oldest one you have. |
| `limit` | query | integer | no | 1 to 200; default `50` | Messages to return. Default 50. |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `can_write` | boolean | yes |  | Whether they can still be written to. |
| `messages` | array of [`DirectMessage`](#directmessage) | yes |  | The newest ones, oldest first. |
| `more` | boolean | yes |  | Whether there are older ones. |
| `read_seq` | integer | yes |  | The newest seq you have read. |
| `with` | [`Person`](#person) | yes |  |  |

### POST /api/conversations/{user_id}/messages

Send a direct message

Write to one person. Only the two of you can read it.

|  |  |
|---|---|
| Who may call | browser session or API key, anyone signed in |
| MCP tool | [`send_direct_message`](mcp.md#send_direct_message) |
| Errors | 400, 401, 403, 404, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `user_id` | path | integer | yes | at least 1 | The other person's id, from list_people. |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |
| `text` | string | yes | at most 2000 characters | 1 to 2000 characters. |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `message` | [`DirectMessage`](#directmessage) | yes |  |  |
| `ok` | boolean | yes |  |  |

### POST /api/conversations/{user_id}/messages/{seq}/delete

Delete a direct message

Take back a message of your own, for both of you. It cannot be undone.

|  |  |
|---|---|
| Who may call | browser session or API key, anyone signed in |
| MCP tool | [`delete_direct_message`](mcp.md#delete_direct_message) |
| Errors | 400, 401, 403, 404, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `user_id` | path | integer | yes | at least 1 | The other person's id. |
| `seq` | path | integer | yes |  | The message's seq. |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `message` | [`DirectMessage`](#directmessage) | yes |  |  |
| `ok` | boolean | yes |  |  |

### POST /api/conversations/{user_id}/messages/{seq}/edit

Edit a direct message

Change a message of your own.

|  |  |
|---|---|
| Who may call | browser session or API key, anyone signed in |
| MCP tool | [`edit_direct_message`](mcp.md#edit_direct_message) |
| Errors | 400, 401, 403, 404, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `user_id` | path | integer | yes | at least 1 | The other person's id. |
| `seq` | path | integer | yes |  | The message's seq. |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |
| `text` | string | yes | at most 2000 characters | 1 to 2000 characters. |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `message` | [`DirectMessage`](#directmessage) | yes |  |  |
| `ok` | boolean | yes |  |  |

### POST /api/conversations/{user_id}/read

Mark a conversation read

Mark a conversation read up to a message. It never goes back.

|  |  |
|---|---|
| Who may call | browser session or API key, anyone signed in |
| MCP tool | [`mark_conversation_read`](mcp.md#mark_conversation_read) |
| Errors | 400, 401, 403, 404, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `user_id` | path | integer | yes | at least 1 | The other person's id. |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |
| `seq` | integer | yes |  | The newest message you have seen. |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `ok` | boolean | yes |  |  |
| `read_seq` | integer | yes |  |  |

### GET /api/people

List the people here

Everyone with an account that works, yourself included, with their avatars.

|  |  |
|---|---|
| Who may call | browser session or API key, anyone signed in |
| MCP tool | [`list_people`](mcp.md#list_people) |
| Errors | 400, 401, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `limit` | query | integer | no | 1 to 1000; default `200` | Rows to return. Default 200. |
| `offset` | query | integer | no | at least 0 | Rows to skip: the next value of the previous page. |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `next` | integer or null | yes |  | Offset of the next page, or null on the last one. |
| `people` | array of [`Person`](#person) | yes |  | By name. |
| `total` | integer | yes |  |  |

### GET /api/people/{user_id}/avatar.png

Someone's avatar picture

|  |  |
|---|---|
| Who may call | browser session or API key, anyone signed in |
| MCP tool | None, HTTP only: Picture bytes: MCP messages are JSON. GET this address with the same key. |
| Errors | 400, 401, 404, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `user_id` | path | integer | yes | at least 1 |  |
| `v` | query | integer | no |  | The picture's version, from the avatar's image: a new picture has a new address. |

**Reply 200**: 128 by 128 pixels

Text, as `image/png`.

## Yes or no play

| Method | Path | Summary | Who may call |
|---|---|---|---|
| POST | [`/api/games/{id}/answer`](#post-apigamesidanswer) | Answer the question | browser session or API key, anyone signed in |
| POST | [`/api/games/{id}/late-answer`](#post-apigamesidlate-answer) | Take a late answer | browser session or API key, anyone signed in |
| POST | [`/api/games/{id}/pause`](#post-apigamesidpause) | Pause the game | browser session or API key, anyone signed in |
| GET | [`/api/games/{id}/questions`](#get-apigamesidquestions) | Get the yes or no questions | browser session or API key, anyone signed in |
| POST | [`/api/games/{id}/quiet`](#post-apigamesidquiet) | Say what was done in a silence | browser session or API key, anyone signed in |
| POST | [`/api/games/{id}/shown`](#post-apigamesidshown) | Say what the screen shows | browser session or API key, anyone signed in |
| POST | [`/api/games/{id}/speaking`](#post-apigamesidspeaking) | Speak the questions here | browser session or API key, anyone signed in |
| POST | [`/api/games/{id}/wait`](#post-apigamesidwait) | Wait for an answer | browser session or API key, anyone signed in |
| GET | [`/api/voice`](#get-apivoice) | See your yes or no settings | browser session or API key, anyone signed in |
| POST | [`/api/voice`](#post-apivoice) | Change your yes or no settings | browser session or API key, anyone signed in |
| GET | [`/api/voice/agent`](#get-apivoiceagent) | Get the agent instructions | browser session or API key, anyone signed in |
| POST | [`/api/voice/agent`](#post-apivoiceagent) | Change the agent instructions | browser session only, anyone signed in |
| GET | [`/api/voice/agents`](#get-apivoiceagents) | List the agents' own settings | browser session only, anyone signed in |
| POST | [`/api/voice/agents/reset`](#post-apivoiceagentsreset) | Reset an agent's own settings | browser session or API key, anyone signed in |
| GET | [`/api/voice/day`](#get-apivoiceday) | See today's answers | browser session or API key, anyone signed in |
| POST | [`/api/voice/mode`](#post-apivoicemode) | Change how it asks right now | browser session or API key, anyone signed in |
| POST | [`/api/voice/notes`](#post-apivoicenotes) | Save notes about the player | browser session or API key, anyone signed in |
| POST | [`/api/voice/pace`](#post-apivoicepace) | Change the pace | browser session or API key, anyone signed in |
| POST | [`/api/voice/silence`](#post-apivoicesilence) | Change what happens in a silence | browser session or API key, anyone signed in |
| GET | [`/api/voice/start`](#get-apivoicestart) | Start playing | browser session or API key, anyone signed in |
| GET | [`/api/voice/starter`](#get-apivoicestarter) | Get the starter instructions | browser session or API key, anyone signed in |
| POST | [`/api/voice/style`](#post-apivoicestyle) | Change how the game speaks | browser session or API key, anyone signed in |

### POST /api/games/{id}/answer

Answer the question

Send the player's yes or no, or default after silence. The game makes the move. The reply has what the move did, and the next question when one is open already.

|  |  |
|---|---|
| Who may call | browser session or API key, anyone signed in |
| MCP tool | [`answer_question`](mcp.md#answer_question) |
| Errors | 400, 401, 403, 404, 409, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `id` | path | string | yes | at least 1 characters |  |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `answer` | string | yes | one of `yes`, `no`, `default` | yes, no, or default for the default move after silence. Silence is not a yes. |
| `by` | string | yes | one of `player`, `assistant`, `game` | Who gave it: player, assistant for one who reports the player's own answer, or game for default. |
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |
| `heard` | string | no | at most 300 characters; default `` | The words you heard, as you heard them, for the player's helpers. Up to 300 characters. |
| `how` | [`VoiceHow`](#voicehow) or null | no |  | For the game's own page: how the answer came. |
| `move` | string | yes |  | The move of the question being answered: the first of questions. |
| `ms` | integer or null | no |  | How long the player took from the end of the question, in milliseconds, when you know it. |
| `prompted` | boolean | no | default `false` | Whether the question before the answer had "say yes" in it. |
| `version` | integer | yes |  | The version get_questions gave. |
| `wait_seconds` | integer or null | no | 0 to 50 | Wait up to this many seconds, 0 to 50, for the next question to open, and answer as soon as one does. Left out, an MCP tool waits 20 and anything else 0. |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `ask_after_ms` | integer | yes |  | How long to leave the player in peace before asking, in milliseconds. Above 0 after a no to rolling. |
| `changed` | boolean | yes |  | With answer_question and take_late_answer: whether the board changed. |
| `default` | string or null | yes |  | The move made after silence, or null. |
| `happened` | string | yes |  | What is new since your last call and already on the player's screen. Say it before the question. |
| `instructions_version` | integer | yes |  | When it is not the one you read, call get_agent_instructions again. |
| `late_move` | string or null | yes |  | The question the game last answered by itself, while take_late_answer can still reach it, or null. |
| `lines` | array of [`VoiceLine`](#voiceline) | no |  | For the game's own page: what is in happened, step by step. |
| `ok` | boolean | yes |  |  |
| `pace` | [`VoicePace`](#voicepace) | yes |  |  |
| `praise` | string | yes |  | What to say to a yes or no just sent, or empty. |
| `questions` | array of [`VoiceQuestion`](#voicequestion) | yes |  | The choices, the most obvious move first. Ask only the first; a no brings the next. |
| `recent` | array of [`VoiceAnswer`](#voiceanswer) | yes |  | The player's latest answers and silences, the newest last: how it is going right now. |
| `said` | string | yes |  | What to say about a move the game has just made by itself, or empty. The player did not choose it. |
| `screen` | [`VoiceScreen`](#voicescreen) | yes |  | What the player's own screen shows. |
| `showing` | array of [`VoiceShowing`](#voiceshowing) | yes |  | What is new and still on its way to the screen, the first to appear first. Say each one when its in_ms has passed, not before. It is told once. |
| `silence` | [`SilencePrompts`](#silenceprompts) | no |  | For the game's own page: what to do while nobody answers. |
| `spoken_by` | string | yes |  | Who asks the questions out loud: game when a page of the game speaks them, so do not repeat them, or you when nothing else does. |
| `state` | [`VoiceState`](#voicestate) | yes |  |  |
| `tone` | [`VoiceTone`](#voicetone) | yes |  |  |
| `version` | integer | yes |  | Send it back with the answer. |
| `you` | [`VoiceYou`](#voiceyou) or null | yes |  | The player's money, space and stalls, or null when they are not in the game. |

### POST /api/games/{id}/late-answer

Take a late answer

Use an answer that came after the game had made the default move. The game goes back and makes the player's move instead, unless another person has moved since. From then on it waits longer.

|  |  |
|---|---|
| Who may call | browser session or API key, anyone signed in |
| MCP tool | [`take_late_answer`](mcp.md#take_late_answer) |
| Errors | 400, 401, 403, 404, 409, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `id` | path | string | yes | at least 1 characters |  |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `answer` | string | yes | one of `yes`, `no` |  |
| `by` | string | yes | one of `player`, `assistant` | player, or assistant for one who reports the player's own answer. |
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |
| `ms` | integer or null | no |  | How long the player took from the end of the question, in milliseconds, when you know it. |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `ask_after_ms` | integer | yes |  | How long to leave the player in peace before asking, in milliseconds. Above 0 after a no to rolling. |
| `changed` | boolean | yes |  | With answer_question and take_late_answer: whether the board changed. |
| `default` | string or null | yes |  | The move made after silence, or null. |
| `happened` | string | yes |  | What is new since your last call and already on the player's screen. Say it before the question. |
| `instructions_version` | integer | yes |  | When it is not the one you read, call get_agent_instructions again. |
| `late_move` | string or null | yes |  | The question the game last answered by itself, while take_late_answer can still reach it, or null. |
| `lines` | array of [`VoiceLine`](#voiceline) | no |  | For the game's own page: what is in happened, step by step. |
| `ok` | boolean | yes |  |  |
| `pace` | [`VoicePace`](#voicepace) | yes |  |  |
| `praise` | string | yes |  | What to say to a yes or no just sent, or empty. |
| `questions` | array of [`VoiceQuestion`](#voicequestion) | yes |  | The choices, the most obvious move first. Ask only the first; a no brings the next. |
| `recent` | array of [`VoiceAnswer`](#voiceanswer) | yes |  | The player's latest answers and silences, the newest last: how it is going right now. |
| `said` | string | yes |  | What to say about a move the game has just made by itself, or empty. The player did not choose it. |
| `screen` | [`VoiceScreen`](#voicescreen) | yes |  | What the player's own screen shows. |
| `showing` | array of [`VoiceShowing`](#voiceshowing) | yes |  | What is new and still on its way to the screen, the first to appear first. Say each one when its in_ms has passed, not before. It is told once. |
| `silence` | [`SilencePrompts`](#silenceprompts) | no |  | For the game's own page: what to do while nobody answers. |
| `spoken_by` | string | yes |  | Who asks the questions out loud: game when a page of the game speaks them, so do not repeat them, or you when nothing else does. |
| `state` | [`VoiceState`](#voicestate) | yes |  |  |
| `tone` | [`VoiceTone`](#voicetone) | yes |  |  |
| `version` | integer | yes |  | Send it back with the answer. |
| `you` | [`VoiceYou`](#voiceyou) or null | yes |  | The player's money, space and stalls, or null when they are not in the game. |

### POST /api/games/{id}/pause

Pause the game

Stop the game for everyone at the table, or go on. For the player's assistants only: never ask the player about it. Anyone seated may.

|  |  |
|---|---|
| Who may call | browser session or API key, anyone signed in |
| MCP tool | [`pause_game`](mcp.md#pause_game) |
| Errors | 400, 401, 403, 404, 409, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `id` | path | string | yes | at least 1 characters |  |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |
| `paused` | boolean | yes |  | true stops the game for everyone, false goes on. |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `game` | [`Game`](#game) | no |  |  |
| `happened` | string | no |  | What a move did, in words. |
| `id` | string | no |  | The table's id. |
| `ok` | boolean | yes |  |  |
| `paused` | boolean | no |  |  |
| `rev` | integer | no |  | Goes up with every change to the table. |
| `seats` | array of [`GameSitting`](#gamesitting) | no |  | Who sits at a table that has not started. |
| `set` | any | no |  | The options that were sent, as they are now. |
| `status` | [`GameStatus`](#gamestatus) | no |  |  |
| `version` | integer | no |  | The board's version, to send with a move. |
| `view` | [`GameView`](#gameview) | no |  | The board as you see it. Not there in a lobby. |

### GET /api/games/{id}/questions

Get the yes or no questions

The player's choices now, as yes or no questions with the most obvious move first, what happened before them, and the default move. Call it at the start, and again with wait_seconds while state is wait.

|  |  |
|---|---|
| Who may call | browser session or API key, anyone signed in |
| MCP tool | [`get_questions`](mcp.md#get_questions) |
| Errors | 400, 401, 404, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `id` | path | string | yes | at least 1 characters |  |
| `wait_seconds` | query | integer | no | 0 to 50 | Wait up to this many seconds, 0 to 50, for a question to open, and answer as soon as one does. Left out, an MCP tool waits 20 and anything else 0. |
| `since` | query | integer | no |  | Tell what happened after this version. Left out, an MCP tool gets only what it has not been told yet, and anything else what happened since the player last moved. |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `ask_after_ms` | integer | yes |  | How long to leave the player in peace before asking, in milliseconds. Above 0 after a no to rolling. |
| `changed` | boolean | yes |  | With answer_question and take_late_answer: whether the board changed. |
| `default` | string or null | yes |  | The move made after silence, or null. |
| `happened` | string | yes |  | What is new since your last call and already on the player's screen. Say it before the question. |
| `instructions_version` | integer | yes |  | When it is not the one you read, call get_agent_instructions again. |
| `late_move` | string or null | yes |  | The question the game last answered by itself, while take_late_answer can still reach it, or null. |
| `lines` | array of [`VoiceLine`](#voiceline) | no |  | For the game's own page: what is in happened, step by step. |
| `ok` | boolean | yes |  |  |
| `pace` | [`VoicePace`](#voicepace) | yes |  |  |
| `praise` | string | yes |  | What to say to a yes or no just sent, or empty. |
| `questions` | array of [`VoiceQuestion`](#voicequestion) | yes |  | The choices, the most obvious move first. Ask only the first; a no brings the next. |
| `recent` | array of [`VoiceAnswer`](#voiceanswer) | yes |  | The player's latest answers and silences, the newest last: how it is going right now. |
| `said` | string | yes |  | What to say about a move the game has just made by itself, or empty. The player did not choose it. |
| `screen` | [`VoiceScreen`](#voicescreen) | yes |  | What the player's own screen shows. |
| `showing` | array of [`VoiceShowing`](#voiceshowing) | yes |  | What is new and still on its way to the screen, the first to appear first. Say each one when its in_ms has passed, not before. It is told once. |
| `silence` | [`SilencePrompts`](#silenceprompts) | no |  | For the game's own page: what to do while nobody answers. |
| `spoken_by` | string | yes |  | Who asks the questions out loud: game when a page of the game speaks them, so do not repeat them, or you when nothing else does. |
| `state` | [`VoiceState`](#voicestate) | yes |  |  |
| `tone` | [`VoiceTone`](#voicetone) | yes |  |  |
| `version` | integer | yes |  | Send it back with the answer. |
| `you` | [`VoiceYou`](#voiceyou) or null | yes |  | The player's money, space and stalls, or null when they are not in the game. |

### POST /api/games/{id}/quiet

Say what was done in a silence

Keep what the page did while nobody answered, for the player's helpers.

|  |  |
|---|---|
| Who may call | browser session or API key, anyone signed in |
| MCP tool | None, HTTP only: For the game's own page, which says what it did in a silence. |
| Errors | 400, 401, 403, 404, 409, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `id` | path | string | yes | at least 1 characters |  |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |
| `does` | [`SilenceDoes`](#silencedoes) or null | no |  |  |
| `event` | [`SilenceEvent`](#silenceevent) | yes |  |  |
| `move` | string | yes |  | The move of the question that is open. |
| `seconds` | integer | yes | at most 86400 | How long the silence before it was, or how long a sound held, in seconds. |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `ok` | boolean | yes |  |  |

### POST /api/games/{id}/shown

Say what the screen shows

Say what this page shows of a table, so that an agent does not talk about a move before the player can see it. It holds for 20 seconds.

|  |  |
|---|---|
| Who may call | browser session or API key, anyone signed in |
| MCP tool | None, HTTP only: For the game's own page, which says what it shows. |
| Errors | 400, 401, 403, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `id` | path | string | yes | at least 1 characters |  |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |
| `moving` | boolean | yes |  | Whether something is still moving. |
| `on` | boolean | yes |  | false when the page is hidden or shows something else now. |
| `page` | string | yes | 1 to 40 characters | A name the page made up for itself. |
| `version` | integer | yes |  | The last version whose moves the page has shown. |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `ok` | boolean | yes |  |  |

### POST /api/games/{id}/speaking

Speak the questions here

Say that this page speaks the questions of a table. It holds for 20 seconds.

|  |  |
|---|---|
| Who may call | browser session or API key, anyone signed in |
| MCP tool | None, HTTP only: For the game's own page, which says that it speaks. |
| Errors | 400, 401, 403, 404, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `id` | path | string | yes | at least 1 characters |  |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `backup` | boolean | no | default `false` | true asks to stand in for an agent that has gone quiet. It is refused while there is none, or while the agent is still in time. |
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |
| `move` | string or null | no |  |  |
| `on` | boolean | yes |  | false lets another page speak. |
| `page` | string | yes | 1 to 40 characters | A name the page made up for itself. |
| `utc_offset_min` | integer or null | no |  | The page's distance from UTC, in minutes, so a day starts at the player's midnight. |
| `version` | integer or null | no |  | With move: the question the page has just finished asking. |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `agent_here` | boolean | yes |  | Whether an agent has been heard from at this table in the last minute and a half. |
| `ok` | boolean | yes |  |  |
| `speaks` | boolean | yes |  | Whether this page is the one that speaks. Another one may be. |

### POST /api/games/{id}/wait

Wait for an answer

Wait for the player's answer after you have asked. It comes back when somebody has answered or tapped, or when it is time to say something again, with the words. Call it after every question and after everything it has you say, until its state is moved or paused.

|  |  |
|---|---|
| Who may call | browser session or API key, anyone signed in |
| MCP tool | [`wait_for_answer`](mcp.md#wait_for_answer) |
| Errors | 400, 401, 403, 404, 409, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `id` | path | string | yes | at least 1 characters |  |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |
| `move` | string | yes |  | The move of that question. |
| `version` | integer | yes |  | The version of the question you have just asked. |
| `wait_seconds` | integer or null | no | 0 to 50 | Wait up to this many seconds, 0 to 50, and answer as soon as there is something to do. Left out it is 50. |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `next` | object or null | yes |  | With moved: what get_questions says now. |
| `next.ask_after_ms` | integer | yes |  | How long to leave the player in peace before asking, in milliseconds. Above 0 after a no to rolling. |
| `next.changed` | boolean | yes |  | With answer_question and take_late_answer: whether the board changed. |
| `next.default` | string or null | yes |  | The move made after silence, or null. |
| `next.happened` | string | yes |  | What is new since your last call and already on the player's screen. Say it before the question. |
| `next.instructions_version` | integer | yes |  | When it is not the one you read, call get_agent_instructions again. |
| `next.late_move` | string or null | yes |  | The question the game last answered by itself, while take_late_answer can still reach it, or null. |
| `next.lines` | array of [`VoiceLine`](#voiceline) | no |  | For the game's own page: what is in happened, step by step. |
| `next.ok` | boolean | yes |  |  |
| `next.pace` | [`VoicePace`](#voicepace) | yes |  |  |
| `next.praise` | string | yes |  | What to say to a yes or no just sent, or empty. |
| `next.questions` | array of [`VoiceQuestion`](#voicequestion) | yes |  | The choices, the most obvious move first. Ask only the first; a no brings the next. |
| `next.recent` | array of [`VoiceAnswer`](#voiceanswer) | yes |  | The player's latest answers and silences, the newest last: how it is going right now. |
| `next.said` | string | yes |  | What to say about a move the game has just made by itself, or empty. The player did not choose it. |
| `next.screen` | [`VoiceScreen`](#voicescreen) | yes |  | What the player's own screen shows. |
| `next.showing` | array of [`VoiceShowing`](#voiceshowing) | yes |  | What is new and still on its way to the screen, the first to appear first. Say each one when its in_ms has passed, not before. It is told once. |
| `next.silence` | [`SilencePrompts`](#silenceprompts) | no |  | For the game's own page: what to do while nobody answers. |
| `next.spoken_by` | string | yes |  | Who asks the questions out loud: game when a page of the game speaks them, so do not repeat them, or you when nothing else does. |
| `next.state` | [`VoiceState`](#voicestate) | yes |  |  |
| `next.tone` | [`VoiceTone`](#voicetone) | yes |  |  |
| `next.version` | integer | yes |  | Send it back with the answer. |
| `next.you` | [`VoiceYou`](#voiceyou) or null | yes |  | The player's money, space and stalls, or null when they are not in the game. |
| `ok` | boolean | yes |  |  |
| `open_seconds` | integer | yes |  | How long the question has been open, in seconds. |
| `prompts_yes` | boolean | yes |  | Whether say has "say yes" in it. Send prompted with a yes that comes after it. |
| `say` | string | yes |  | What to say to the player, or empty. It ends with the question that is open. |
| `state` | [`SilenceState`](#silencestate) | yes |  |  |
| `tell_helper` | string | yes |  | What to tell the helper, quietly, or empty. |

### GET /api/voice

See your yes or no settings

Every yes or no setting of your account in one reply: the pace today, how the game speaks, the notes about the player, and what an agent may do.

|  |  |
|---|---|
| Who may call | browser session or API key, anyone signed in |
| MCP tool | [`get_voice_settings`](mcp.md#get_voice_settings) |
| Errors | 400, 401, 404, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `game_id` | query | string | no |  | Also say how fast this table goes. |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `ask_roll` | boolean | yes |  | Whether it asks before each roll. When false it rolls by itself. |
| `game_change` | [`VoiceGameChange`](#voicegamechange) | no |  | What holds at one table only, until it is kept or dropped with set_voice_style. |
| `game_pace_ms` | integer | no |  | With game_id: how long each move stays up at that table, in milliseconds. |
| `may` | [`AgentMay`](#agentmay) | no |  | What an agent may do. |
| `notes` | [`AgentNotes`](#agentnotes) | no |  | What the player's helpers wrote about them, for every agent. |
| `ok` | boolean | yes |  |  |
| `on` | boolean | yes |  | Whether the game asks this account yes or no questions. |
| `own_notes` | [`AgentOwnNotes`](#agentownnotes) | no |  | Your own notes, which no other agent gets. |
| `pace` | [`VoicePace`](#voicepace) | yes |  |  |
| `silence` | [`SilencePlan`](#silenceplan) | no |  | What happens while nobody answers. set_silence_plan changes it. |
| `style` | [`VoiceStyle`](#voicestyle) | no |  | How the game speaks, from now on. An agent gets its own tone here. |
| `sync` | [`VoiceSync`](#voicesync) | yes |  | Whether the board waits for the voice. |
| `talker` | [`VoiceTalker`](#voicetalker) | yes |  | Who talks with the player. |

### POST /api/voice

Change your yes or no settings

Turn yes or no play on or off for your account; what is left out stays. For the player's assistants only: never ask the player about it.

|  |  |
|---|---|
| Who may call | browser session or API key, anyone signed in |
| MCP tool | [`set_voice_settings`](mcp.md#set_voice_settings) |
| Errors | 400, 401, 403, 429, 503 |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `ask_roll` | boolean | no |  | Ask before each roll. When false the game rolls by itself. |
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |
| `on` | boolean | no |  | Ask yes or no questions on the page, with large buttons. |
| `sync` | [`VoiceSync`](#voicesync) | no |  | board_waits: the next step waits until the voice has said the last one. voice_keeps_up: the board goes on, and the voice leaves out what is old. |
| `talker` | [`VoiceTalker`](#voicetalker) | no |  | Who talks with the player: agent, call for the live call at the table, device for the device's own voice, or nobody. |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `ask_roll` | boolean | yes |  | Whether it asks before each roll. When false it rolls by itself. |
| `game_change` | [`VoiceGameChange`](#voicegamechange) | no |  | What holds at one table only, until it is kept or dropped with set_voice_style. |
| `game_pace_ms` | integer | no |  | With game_id: how long each move stays up at that table, in milliseconds. |
| `may` | [`AgentMay`](#agentmay) | no |  | What an agent may do. |
| `notes` | [`AgentNotes`](#agentnotes) | no |  | What the player's helpers wrote about them, for every agent. |
| `ok` | boolean | yes |  |  |
| `on` | boolean | yes |  | Whether the game asks this account yes or no questions. |
| `own_notes` | [`AgentOwnNotes`](#agentownnotes) | no |  | Your own notes, which no other agent gets. |
| `pace` | [`VoicePace`](#voicepace) | yes |  |  |
| `silence` | [`SilencePlan`](#silenceplan) | no |  | What happens while nobody answers. set_silence_plan changes it. |
| `style` | [`VoiceStyle`](#voicestyle) | no |  | How the game speaks, from now on. An agent gets its own tone here. |
| `sync` | [`VoiceSync`](#voicesync) | yes |  | Whether the board waits for the voice. |
| `talker` | [`VoiceTalker`](#voicetalker) | yes |  | Who talks with the player. |

### GET /api/voice/agent

Get the agent instructions

How to play for the player whose account this is: the guide, the notes about them, and what you may do. Read it before anything else, and follow it.

|  |  |
|---|---|
| Who may call | browser session or API key, anyone signed in |
| MCP tool | [`get_agent_instructions`](mcp.md#get_agent_instructions) |
| Errors | 401, 429, 503 |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `guide` | string | yes |  | How to play with the player. It is the same for everyone, and the notes never change its rules. |
| `instructions_version` | integer | yes |  | Goes up with every change. get_questions has it too: when it differs there, read these again. |
| `may` | [`AgentMay`](#agentmay) | yes |  |  |
| `notes` | [`AgentNotes`](#agentnotes) | yes |  | What this player's helpers wrote about them. |
| `ok` | boolean | yes |  |  |
| `own_notes` | [`AgentOwnNotes`](#agentownnotes) | no |  | Your own notes, which no other agent gets. A person signed in has none. |

### POST /api/voice/agent

Change the agent instructions

Change the notes and the switches; what is left out stays. Only a person signed in can: an agent may write the notes with save_notes, and never changes what it may do.

|  |  |
|---|---|
| Who may call | browser session only, anyone signed in |
| MCP tool | None, HTTP only: An agent does not change what it may do. save_notes writes the notes. |
| Errors | 400, 401, 403, 429, 503 |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `avoid` | string | no | at most 500 characters | What to avoid. |
| `cheer` | string | no | at most 500 characters | What cheers the player on. |
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |
| `may_chat` | boolean | no |  | Whether an agent may send, edit and delete messages. |
| `may_modes` | boolean | no |  | Whether an agent may switch between the modes as it goes. |
| `may_moves` | boolean | no |  | Whether an agent may move without a yes or no question. |
| `may_notes` | boolean | no |  | Whether an agent may write the notes with save_notes. |
| `may_pace` | boolean | no |  | Whether an agent may change the pace and the yes or no settings. |
| `may_pause` | boolean | no |  | Whether an agent may pause the game and go on. |
| `may_tables` | boolean | no |  | Whether an agent may open, start, end and change tables. |
| `may_undo` | boolean | no |  | Whether an agent may undo and redo moves. |
| `means_no` | string | no | at most 500 characters | The sounds, words or signs that mean no. |
| `means_yes` | string | no | at most 500 characters | The sounds, words or signs that mean yes. |
| `other` | string | no | at most 2000 characters | Anything else. |
| `quiet` | string | no | at most 1000 characters | What to do in quiet moments, while the player does not answer. |
| `talk` | string | no | at most 500 characters | What to call the player, and how to talk to them. |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `guide` | string | yes |  | How to play with the player. It is the same for everyone, and the notes never change its rules. |
| `instructions_version` | integer | yes |  | Goes up with every change. get_questions has it too: when it differs there, read these again. |
| `may` | [`AgentMay`](#agentmay) | yes |  |  |
| `notes` | [`AgentNotes`](#agentnotes) | yes |  | What this player's helpers wrote about them. |
| `ok` | boolean | yes |  |  |
| `own_notes` | [`AgentOwnNotes`](#agentownnotes) | no |  | Your own notes, which no other agent gets. A person signed in has none. |

### GET /api/voice/agents

List the agents' own settings

The agents that have settings of their own: one for each API key. The others follow the settings for everyone.

|  |  |
|---|---|
| Who may call | browser session only, anyone signed in |
| MCP tool | None, HTTP only: For the player's helpers. An agent sees its own in get_agent_instructions. |
| Errors | 401, 403, 429, 503 |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `agents` | array of [`AgentOwn`](#agentown) | yes |  |  |
| `ok` | boolean | yes |  |  |

### POST /api/voice/agents/reset

Reset an agent's own settings

Let go of everything an agent has set for itself, so that it follows the settings for everyone again.

|  |  |
|---|---|
| Who may call | browser session or API key, anyone signed in |
| MCP tool | [`reset_my_settings`](mcp.md#reset_my_settings) |
| Errors | 400, 401, 403, 404, 429, 503 |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |
| `key_id` | string | no |  | The API key of the agent. An agent leaves it out: it can only reset its own. |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `ok` | boolean | yes |  |  |

### GET /api/voice/day

See today's answers

The player's answers, silences and answer times today, in every game. For the player's assistants.

|  |  |
|---|---|
| Who may call | browser session or API key, anyone signed in |
| MCP tool | [`get_day_summary`](mcp.md#get_day_summary) |
| Errors | 401, 429, 503 |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `day` | [`VoiceDay`](#voiceday) | yes |  |  |
| `heard` | array of [`VoiceHeard`](#voiceheard) | yes |  | The latest answers with the words that were heard, or that came after "say yes". The newest last. |
| `ok` | boolean | yes |  |  |
| `quiet` | array of [`SilenceEntry`](#silenceentry) | yes |  | What the game and the agents did in the latest silences, the newest last. |

### POST /api/voice/mode

Change how it asks right now

Change how the game asks, right now: when it is not working, or when the player is ready for more again. The next question follows it. It goes back to usual by itself after 15 minutes; send it again to keep it. Only no_limit stays: the question is open until the player answers.

|  |  |
|---|---|
| Who may call | browser session or API key, anyone signed in |
| MCP tool | [`set_voice_mode`](mcp.md#set_voice_mode) |
| Errors | 400, 401, 403, 429, 503 |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |
| `mode` | [`VoiceMode`](#voicemode) | yes |  |  |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `ask_roll` | boolean | yes |  | Whether it asks before each roll. When false it rolls by itself. |
| `game_change` | [`VoiceGameChange`](#voicegamechange) | no |  | What holds at one table only, until it is kept or dropped with set_voice_style. |
| `game_pace_ms` | integer | no |  | With game_id: how long each move stays up at that table, in milliseconds. |
| `may` | [`AgentMay`](#agentmay) | no |  | What an agent may do. |
| `notes` | [`AgentNotes`](#agentnotes) | no |  | What the player's helpers wrote about them, for every agent. |
| `ok` | boolean | yes |  |  |
| `on` | boolean | yes |  | Whether the game asks this account yes or no questions. |
| `own_notes` | [`AgentOwnNotes`](#agentownnotes) | no |  | Your own notes, which no other agent gets. |
| `pace` | [`VoicePace`](#voicepace) | yes |  |  |
| `silence` | [`SilencePlan`](#silenceplan) | no |  | What happens while nobody answers. set_silence_plan changes it. |
| `style` | [`VoiceStyle`](#voicestyle) | no |  | How the game speaks, from now on. An agent gets its own tone here. |
| `sync` | [`VoiceSync`](#voicesync) | yes |  | Whether the board waits for the voice. |
| `talker` | [`VoiceTalker`](#voicetalker) | yes |  | Who talks with the player. |

### POST /api/voice/notes

Save notes about the player

Write a note for the next time. Without for_everyone it is your own, which no other agent gets: talk, cheer and other. The notes for everyone also say what means yes and no, what to avoid, and what to do in quiet moments. What is left out stays.

|  |  |
|---|---|
| Who may call | browser session or API key, anyone signed in |
| MCP tool | [`save_notes`](mcp.md#save_notes) |
| Errors | 400, 401, 403, 429, 503 |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `avoid` | string | no | at most 500 characters | What to avoid. |
| `cheer` | string | no | at most 500 characters | What cheers the player on. |
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |
| `for_everyone` | boolean | no | default `false` | true changes it for every agent and for the game itself, and only when a helper has said that it is for everyone. Otherwise it is only yours. A person signed in always changes it for everyone. |
| `means_no` | string | no | at most 500 characters | The sounds, words or signs that mean no. |
| `means_yes` | string | no | at most 500 characters | The sounds, words or signs that mean yes. |
| `other` | string | no | at most 2000 characters | Anything else. |
| `quiet` | string | no | at most 1000 characters | What to do in quiet moments, while the player does not answer. |
| `replace` | boolean | no | default `false` | true puts the text in place of the note. Otherwise it goes on a new line under what is there. |
| `talk` | string | no | at most 500 characters | What to call the player, and how to talk to them. |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `instructions_version` | integer | yes |  |  |
| `notes` | [`AgentNotes`](#agentnotes) | yes |  | The notes for everyone. |
| `ok` | boolean | yes |  |  |
| `own_notes` | [`AgentOwnNotes`](#agentownnotes) | no |  | Your own notes, which no other agent gets. |

### POST /api/voice/pace

Change the pace

Change the pace one small step; what is left out stays. normal goes back to the usual. For the player's assistants only: never ask the player about it.

|  |  |
|---|---|
| Who may call | browser session or API key, anyone signed in |
| MCP tool | [`set_voice_pace`](mcp.md#set_voice_pace) |
| Errors | 400, 401, 403, 404, 429, 503 |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `asks` | [`VoiceStep`](#voicestep) | no |  | How often one choice is asked about: more is two times, less is one time. It holds for today. |
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |
| `game_id` | string | no |  | The table game_pace is for. |
| `game_pace` | [`VoiceStep`](#voicestep) | no |  | How fast the other players' moves follow each other: more is faster. It needs game_id, and only the table's host or an admin may. |
| `speech` | [`VoiceStep`](#voicestep) | no |  | How fast the voice speaks: more is faster, less is slower. |
| `wait` | [`VoiceStep`](#voicestep) | no |  | How long the game waits for an answer: more gives the player more time. It holds for today. |
| `wait_seconds` | integer | no | 3 to 60 | How long the game waits for an answer, in seconds, 3 to 60. It holds for today. |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `ask_roll` | boolean | yes |  | Whether it asks before each roll. When false it rolls by itself. |
| `game_change` | [`VoiceGameChange`](#voicegamechange) | no |  | What holds at one table only, until it is kept or dropped with set_voice_style. |
| `game_pace_ms` | integer | no |  | With game_id: how long each move stays up at that table, in milliseconds. |
| `may` | [`AgentMay`](#agentmay) | no |  | What an agent may do. |
| `notes` | [`AgentNotes`](#agentnotes) | no |  | What the player's helpers wrote about them, for every agent. |
| `ok` | boolean | yes |  |  |
| `on` | boolean | yes |  | Whether the game asks this account yes or no questions. |
| `own_notes` | [`AgentOwnNotes`](#agentownnotes) | no |  | Your own notes, which no other agent gets. |
| `pace` | [`VoicePace`](#voicepace) | yes |  |  |
| `silence` | [`SilencePlan`](#silenceplan) | no |  | What happens while nobody answers. set_silence_plan changes it. |
| `style` | [`VoiceStyle`](#voicestyle) | no |  | How the game speaks, from now on. An agent gets its own tone here. |
| `sync` | [`VoiceSync`](#voicesync) | yes |  | Whether the board waits for the voice. |
| `talker` | [`VoiceTalker`](#voicetalker) | yes |  | Who talks with the player. |

### POST /api/voice/silence

Change what happens in a silence

Change what happens while nobody answers: how soon the question comes again and in which way, and what follows a long silence. It holds for the game's own page, live calls and every agent, from the next question on. What is left out stays.

|  |  |
|---|---|
| Who may call | browser session or API key, anyone signed in |
| MCP tool | [`set_silence_plan`](mcp.md#set_silence_plan) |
| Errors | 400, 401, 403, 429, 503 |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `backup` | boolean | no |  | Whether the open game page asks by itself when the agent has gone quiet. |
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |
| `hold_seconds` | integer | no | 3 to 60 | Seconds a sound may hold back the next ask, 3 to 60. |
| `long_does` | [`SilenceAfter`](#silenceafter) | no |  |  |
| `long_every_seconds` | integer | no | 10 to 600 | Seconds between the asks in a long silence, 10 to 600. |
| `long_minutes` | integer | no | 1 to 60 | Minutes until it is a long silence, 1 to 60. |
| `preset` | [`SilencePreset`](#silencepreset) | no |  | patient, normal or moving: sets the steps and the gaps. It comes first, so that anything sent with it still counts. |
| `repeat_seconds` | integer | no | 5 to 300 | Seconds between the asks after the last step, 5 to 300. |
| `steps` | array of [`SilenceStep`](#silencestep) | no |  | The whole list of steps, 1 to 8. At least one of them asks. |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `ok` | boolean | yes |  |  |
| `silence` | [`SilencePlan`](#silenceplan) | yes |  |  |

### GET /api/voice/start

Start playing

Everything to start playing with a player, in one call: the guide, the notes about them, their settings, their tables, and the first question. Call it before anything else, and follow the guide.

|  |  |
|---|---|
| Who may call | browser session or API key, anyone signed in |
| MCP tool | [`start_play`](mcp.md#start_play) |
| Errors | 401, 429, 503 |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `account` | [`PlayAccount`](#playaccount) | yes |  |  |
| `guide` | string | yes |  | How to play with the player. Follow all of it. |
| `instructions_version` | integer | yes |  | Goes up when the notes or what you may do change. |
| `ok` | boolean | yes |  |  |
| `questions` | object or null | yes |  | What get_questions says about the table, when there is exactly one. |
| `questions.ask_after_ms` | integer | yes |  | How long to leave the player in peace before asking, in milliseconds. Above 0 after a no to rolling. |
| `questions.changed` | boolean | yes |  | With answer_question and take_late_answer: whether the board changed. |
| `questions.default` | string or null | yes |  | The move made after silence, or null. |
| `questions.happened` | string | yes |  | What is new since your last call and already on the player's screen. Say it before the question. |
| `questions.instructions_version` | integer | yes |  | When it is not the one you read, call get_agent_instructions again. |
| `questions.late_move` | string or null | yes |  | The question the game last answered by itself, while take_late_answer can still reach it, or null. |
| `questions.lines` | array of [`VoiceLine`](#voiceline) | no |  | For the game's own page: what is in happened, step by step. |
| `questions.ok` | boolean | yes |  |  |
| `questions.pace` | [`VoicePace`](#voicepace) | yes |  |  |
| `questions.praise` | string | yes |  | What to say to a yes or no just sent, or empty. |
| `questions.questions` | array of [`VoiceQuestion`](#voicequestion) | yes |  | The choices, the most obvious move first. Ask only the first; a no brings the next. |
| `questions.recent` | array of [`VoiceAnswer`](#voiceanswer) | yes |  | The player's latest answers and silences, the newest last: how it is going right now. |
| `questions.said` | string | yes |  | What to say about a move the game has just made by itself, or empty. The player did not choose it. |
| `questions.screen` | [`VoiceScreen`](#voicescreen) | yes |  | What the player's own screen shows. |
| `questions.showing` | array of [`VoiceShowing`](#voiceshowing) | yes |  | What is new and still on its way to the screen, the first to appear first. Say each one when its in_ms has passed, not before. It is told once. |
| `questions.silence` | [`SilencePrompts`](#silenceprompts) | no |  | For the game's own page: what to do while nobody answers. |
| `questions.spoken_by` | string | yes |  | Who asks the questions out loud: game when a page of the game speaks them, so do not repeat them, or you when nothing else does. |
| `questions.state` | [`VoiceState`](#voicestate) | yes |  |  |
| `questions.tone` | [`VoiceTone`](#voicetone) | yes |  |  |
| `questions.version` | integer | yes |  | Send it back with the answer. |
| `questions.you` | [`VoiceYou`](#voiceyou) or null | yes |  | The player's money, space and stalls, or null when they are not in the game. |
| `settings` | object | yes |  | Every setting, with the notes about the player and what you may do. |
| `settings.ask_roll` | boolean | yes |  | Whether it asks before each roll. When false it rolls by itself. |
| `settings.game_change` | [`VoiceGameChange`](#voicegamechange) | no |  | What holds at one table only, until it is kept or dropped with set_voice_style. |
| `settings.game_pace_ms` | integer | no |  | With game_id: how long each move stays up at that table, in milliseconds. |
| `settings.may` | [`AgentMay`](#agentmay) | no |  | What an agent may do. |
| `settings.notes` | [`AgentNotes`](#agentnotes) | no |  | What the player's helpers wrote about them, for every agent. |
| `settings.ok` | boolean | yes |  |  |
| `settings.on` | boolean | yes |  | Whether the game asks this account yes or no questions. |
| `settings.own_notes` | [`AgentOwnNotes`](#agentownnotes) | no |  | Your own notes, which no other agent gets. |
| `settings.pace` | [`VoicePace`](#voicepace) | yes |  |  |
| `settings.silence` | [`SilencePlan`](#silenceplan) | no |  | What happens while nobody answers. set_silence_plan changes it. |
| `settings.style` | [`VoiceStyle`](#voicestyle) | no |  | How the game speaks, from now on. An agent gets its own tone here. |
| `settings.sync` | [`VoiceSync`](#voicesync) | yes |  | Whether the board waits for the voice. |
| `settings.talker` | [`VoiceTalker`](#voicetalker) | yes |  | Who talks with the player. |
| `starter_version` | integer | yes |  | The newest version of the starter instructions. When yours has a lower number, tell the assistant that get_starter_instructions has a newer text. |
| `tables` | array of [`PlayTable`](#playtable) | yes |  | The games being played with the player in them. With more than one, ask the assistant which. |

### GET /api/voice/starter

Get the starter instructions

The text to paste once into an agent's own instructions, with the player's name and their yes and no filled in.

|  |  |
|---|---|
| Who may call | browser session or API key, anyone signed in |
| MCP tool | [`get_starter_instructions`](mcp.md#get_starter_instructions) |
| Errors | 400, 401, 429, 503 |

**Parameters**

| Name | In | Type | Required | Limits | Description |
|---|---|---|---|---|---|
| `player` | query | [`VoicePlayer`](#voiceplayer) | no |  | How the player answers: clear, repeats or sounds. Left out: as your settings have it. |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `game` | string | yes |  | The part that is only for Monopoly Junior. |
| `ok` | boolean | yes |  |  |
| `player` | [`VoicePlayer`](#voiceplayer) | yes |  |  |
| `speak` | string | yes |  | How to speak and listen: the part that holds for every game. |
| `text` | string | yes |  | The whole text, to paste into an agent's own instructions. |
| `version` | integer | yes |  | Goes up when the game has a newer text. It is also in the text. |

### POST /api/voice/style

Change how the game speaks

Change how you speak to the player: energy, encouragement, style and simple are your own, and no other agent gets them. With for_everyone it changes how the game and every agent speak, and then also the nicknames, the words and how the player answers. What is left out stays, and the next question already follows it.

|  |  |
|---|---|
| Who may call | browser session or API key, anyone signed in |
| MCP tool | [`set_voice_style`](mcp.md#set_voice_style) |
| Errors | 400, 401, 403, 404, 429, 503 |

**Request body**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `add_nickname` | string | no | at most 40 characters | One more nickname, up to 40 characters, added to the ones that are there. |
| `ask_place_words` | string | no | at most 160 characters | The question about a free stall, such as "{name}, do you want the {space}?", up to 160 characters. It must have {space} in it. Empty goes back to the game's own. |
| `ask_roll_words` | string | no | at most 160 characters | The question about rolling, such as "Want to roll?", up to 160 characters. The hello and "Your turn!" come before it, unless it has {name} in it. Empty goes back to the game's own. |
| `change` | [`VoiceSettle`](#voicesettle) | no |  | Settle an earlier change for one game: keep makes it hold from now on, drop takes it back. |
| `csrf_token` | string | no |  | From GET /api/me. Browser sessions only. |
| `encouragement` | [`VoiceEncouragement`](#voiceencouragement) | no |  |  |
| `energy` | [`VoiceEnergy`](#voiceenergy) | no |  |  |
| `for_everyone` | boolean | no | default `false` | true changes it for every agent and for the game itself, and only when a helper has said that it is for everyone. Otherwise it is only yours. A person signed in always changes it for everyone. |
| `game_id` | string | no |  | The table a change for one game is for. |
| `hello` | string | no | at most 80 characters | The hello before a question, such as "Hey {name}!", up to 80 characters. Empty goes back to the game's own. |
| `keep` | boolean | no |  | true holds from now on, false only at the table in game_id. Left out: only there when game_id is sent, and otherwise from now on. |
| `narration` | [`VoiceNarration`](#voicenarration) | no |  | How much is told of the game: lively tells every step of every player, short only each roll and what came of it. lively unless it is changed. |
| `nicknames` | array of string | no |  | The whole list of the player's nicknames, up to 10 of up to 40 characters each: other names the game says besides the account's own. To edit or remove one, send the list as it should be. |
| `player` | [`VoicePlayer`](#voiceplayer) | no |  | How the player answers. A new one also sets roll_no: ask_again for repeats, pause for the others. |
| `praise` | string | no | at most 80 characters | What to say to an answer, such as "I heard you!", up to 80 characters. Empty goes back to the game's own. |
| `roll_no` | [`VoiceRollNo`](#voicerollno) | no |  |  |
| `say_account_name` | boolean | no |  | Whether the game says the account's own name too, and not only the nicknames. On unless it is turned off. |
| `simple` | boolean | no |  | Very short sentences, one fact at a time. On unless it is turned off. |
| `style` | [`VoiceManner`](#voicemanner) | no |  | How questions are put: ask, lead, remind, cheer, or mix for a different one each time. |

**Reply 200**: Success

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `ok` | boolean | yes |  |  |
| `only_one_game` | boolean | yes |  | Whether a change holds at one table only and is still to be kept or dropped. |
| `style` | [`VoiceStyle`](#voicestyle) | yes |  | How the game speaks now: at the table in game_id when that was sent. |

## Schemas

The shapes the routes above refer to by name.

### APIKey

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `agent_key` | boolean | yes |  | A short-lived key another key made for itself (POST /api/keys/self/mint), usually an agent on MCP. |
| `created_at` | string (date-time) | yes |  |  |
| `created_by` | integer | no |  | The admin who made this key for its owner. Absent if the owner made it. |
| `created_by_name` | string | no |  |  |
| `display_name` | string | no |  | The key's owner. On the admin list only. |
| `expired` | boolean | yes |  |  |
| `expires_at` | string (date-time) | no |  |  |
| `id` | string | yes |  |  |
| `last_used_at` | string (date-time) | no |  |  |
| `live` | boolean | yes |  |  |
| `may_mint_keys` | boolean | yes |  | Whether this key may make keys for other accounts. Only the owner, or an instance admin on their own key, switches it on. |
| `may_sign_in` | boolean | yes |  | Whether this key may make a login link for its own account. |
| `minted_by_key` | string | yes |  | The key that made this one, or empty. Revoking that key revokes this one. |
| `name` | string | yes |  |  |
| `revoked` | boolean | yes |  |  |
| `revoked_at` | string (date-time) | no |  |  |
| `role` | string | yes | one of `admin`, `user`, `viewer` |  |
| `user_id` | integer | yes |  |  |

### AgentKey

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `agent_key` | boolean | yes |  | A short-lived key another key made for itself (POST /api/keys/self/mint), usually an agent on MCP. |
| `api_doc_url` | string | no |  | The API reference as Markdown; read it with the same Authorization header. |
| `base_url` | string | yes |  | This server's address. Every route in the API reference is under it. |
| `created_at` | string (date-time) | yes |  |  |
| `created_by` | integer | no |  | The admin who made this key for its owner. Absent if the owner made it. |
| `created_by_name` | string | no |  |  |
| `credential` | string | yes |  | Shown in this response only, and never recoverable. |
| `display_name` | string | no |  | The key's owner. On the admin list only. |
| `expired` | boolean | yes |  |  |
| `expires_at` | string (date-time) | no |  |  |
| `id` | string | yes |  |  |
| `last_used_at` | string (date-time) | no |  |  |
| `live` | boolean | yes |  |  |
| `may_mint_keys` | boolean | yes |  | Whether this key may make keys for other accounts. Only the owner, or an instance admin on their own key, switches it on. |
| `may_sign_in` | boolean | yes |  | Whether this key may make a login link for its own account. |
| `minted_by_key` | string | yes |  | The key that made this one, or empty. Revoking that key revokes this one. |
| `name` | string | yes |  |  |
| `revoke_url` | string | yes |  | POST here with the new key, body {}, to revoke it when the job is done. |
| `revoked` | boolean | yes |  |  |
| `revoked_at` | string (date-time) | no |  |  |
| `role` | string | yes | one of `admin`, `user`, `viewer` |  |
| `usage` | string | yes |  |  |
| `user_id` | integer | yes |  |  |

### AgentMay

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `chat` | boolean | yes |  | Send, edit and delete messages. |
| `modes` | boolean | yes |  | Switch between the modes with set_voice_mode, as it goes. |
| `moves` | boolean | yes |  | Move without a yes or no question: game_move, set_autoplay and set_seat_bot. |
| `notes` | boolean | yes |  | Save notes about the player with save_notes. It never changes these switches. |
| `pace` | boolean | yes |  | Change the pace, and the yes or no settings. |
| `pause` | boolean | yes |  | Pause the game and go on. |
| `tables` | boolean | yes |  | Open, start, end and change tables, and who sits at them. |
| `undo` | boolean | yes |  | Undo and redo moves, and go back to an earlier one. |

### AgentNotes

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `avoid` | string | yes |  | What to avoid. |
| `cheer` | string | yes |  | What cheers the player on. |
| `means_no` | string | yes |  | The sounds, words or signs that mean no. |
| `means_yes` | string | yes |  | The sounds, words or signs that mean yes. |
| `other` | string | yes |  | Anything else. |
| `quiet` | string | yes |  | What to do in quiet moments, while the player does not answer. |
| `talk` | string | yes |  | What to call the player, and how to talk to them. |

### AgentOwn

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `key_id` | string | yes |  |  |
| `name` | string | yes |  | The name of its API key. |
| `notes` | [`AgentOwnNotes`](#agentownnotes) | yes |  |  |
| `only_one_game` | boolean | yes |  | Whether it also has a tone for one table only. |
| `style` | [`VoiceStyleChange`](#voicestylechange) | yes |  | Its tone, where it is not the one for everyone. |

### AgentOwnNotes

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `cheer` | string | yes |  | What cheers the player on when this agent says it. |
| `other` | string | yes |  | Anything else. |
| `talk` | string | yes |  | How this agent talks to the player. |

### Avatar

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `color` | integer | yes |  | The background: a number into the page's 12 colors, from 0. |
| `emoji` | string | no |  | For an emoji: the one emoji. |
| `icon` | string | no |  | For an icon: a Bootstrap icon's name without bi-. |
| `image` | integer | no |  | For a picture: its version, for the v of its address. It changes with every picture. |
| `kind` | string | yes | one of `icon`, `emoji`, `image` |  |

### BoardBand

String.

### BoardEdges

String.

### BoardGround

String.

### BoardMiddle

String.

### BoardMotion

String.

### BoardShape

String.

### BulkReply

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `done` | integer | yes |  | How many items worked. |
| `failed` | integer | yes |  | How many did not. |
| `results` | array of [`BulkResult`](#bulkresult) | yes |  | One per item, in the order they were sent. |

### BulkResult

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `error` | string | no |  | When it failed: the route's words for why. |
| `index` | integer | yes |  | The item's place in items, from 0. |
| `ok` | boolean | yes |  |  |
| `reply` | object | no |  | When it worked: the route's own reply, if it has one. |
| `request_id` | string | no |  | On a 5xx: the reference that finds this failure in the log. |
| `status` | integer | no |  | When it failed: the status the route would have answered. |

### CallClip

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `at` | string (date-time) | yes |  |  |
| `heard` | string | yes |  |  |
| `id` | integer | yes |  |  |
| `kind` | string | yes |  | roll, buy or place. |
| `mark` | [`CallVerdict`](#callverdict) or null | yes |  | What a helper says it was, or null. |
| `ms` | integer | yes |  | How long it is, in milliseconds. |
| `question` | string | yes |  | The question it came after. |
| `verdict` | [`CallVerdict`](#callverdict) or null | yes |  | What was heard in it, or null when nobody listened. |

### CallEnglish

String.

### CallFilter

String.

### CallGeminiVoice

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `language` | [`CallEnglish`](#callenglish) | yes |  |  |
| `thinking` | [`CallLevel`](#calllevel) | yes |  | How long it thinks before it speaks. low answers fastest. |
| `voice` | string | yes |  | The id of a voice from GET /api/calls/voices. |
| `waits` | boolean | yes |  | Whether it is told never to speak while the player does, or left to Gemini's usual way. |

### CallLevel

String.

### CallOpenAiVoice

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `eagerness` | [`CallLevel`](#calllevel) | yes |  | How soon it speaks in a pause. low gives the player the most time. |
| `voice` | string | yes |  | The id of a voice from GET /api/calls/voices. |

### CallProvider

String.

### CallReady

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `gemini` | boolean | yes |  |  |
| `openai` | boolean | yes |  |  |

### CallScore

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `marked` | integer | yes |  |  |
| `right` | integer | yes |  |  |

### CallVerdict

String.

### CallVoice

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `about` | string | yes |  | What it sounds like, in the provider's words, or empty. |
| `accent` | string | yes |  | Its accent, such as British, or empty. |
| `featured` | boolean | yes |  | Whether the provider puts it before the others. |
| `gender` | string | yes |  | female, male, neutral, or empty when the provider does not say. |
| `id` | string | yes |  |  |
| `language` | string | yes |  | The language it was made for, such as English, or empty. |
| `name` | string | yes |  |  |

### Conversation

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `can_write` | boolean | yes |  | Whether they can still be written to. |
| `last_at` | string (date-time) | yes |  |  |
| `last_deleted` | boolean | yes |  |  |
| `last_mine` | boolean | yes |  | Whether you wrote the newest message. |
| `last_text` | string | yes |  | The start of the newest message. Empty when it was deleted. |
| `unread` | integer | yes |  | Messages from them you have not read, counted up to 100. |
| `with` | [`Person`](#person) | yes |  | The other person. |

### DirectMessage

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `at` | string (date-time) | yes |  |  |
| `deleted` | boolean | yes |  |  |
| `edited` | boolean | yes |  |  |
| `seq` | integer | yes |  | Its number in this conversation; higher is newer. |
| `text` | string | yes |  | Empty when it was deleted. |
| `user_id` | integer | yes |  | Who wrote it. |

### Error

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `code` | string | no | one of `not_authenticated`, `not_admin`, `view_only`, `session_only`, `owner_required`, `owner_protected`, `key_minting_off`, `service_account`, `not_found`, `invalid`, `conflict`, `rate_limited`, `forbidden`, `bad_bundle`, `format_unsupported`, `app_mismatch`, `unknown_part`, `too_large`, `maintenance` | On a 4xx: why, for a program to branch on (error is for a person). The list is closed. |
| `error` | string | yes |  |  |
| `field` | string | no |  | On a 400 about one field: its name. |
| `request_id` | string | no |  | On a 5xx: the reference that finds this failure in the log. |

### File

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `chunks` | integer | yes |  |  |
| `created_at` | string (date-time) | yes |  |  |
| `id` | string | yes |  |  |
| `name` | string | yes |  |  |
| `received` | integer | yes |  |  |
| `size` | integer | yes |  |  |
| `state` | string | yes | one of `uploading`, `ready` |  |
| `type` | string | yes |  |  |

### Game

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `ask_buy` | boolean | yes |  | Whether people are asked before a stall is bought. |
| `can_redo` | boolean | yes |  |  |
| `can_undo` | boolean | yes |  |  |
| `closing` | integer | yes |  | The park closes after this many rounds and the richest player wins; 0 never closes. |
| `created_at` | string (date-time) | yes |  |  |
| `held` | boolean | yes |  | Whether the computer players wait after an undo, until someone moves or resumes. |
| `host_id` | integer | yes |  | The account that opened the table and may change it. |
| `id` | string | yes |  |  |
| `max_players` | integer | yes |  |  |
| `may_undo` | boolean | yes |  | Whether you may undo and redo here. |
| `name` | string | yes |  |  |
| `next_id` | string or null | yes |  | The table made by "play again", once there is one. |
| `pace_ms` | integer | yes |  | How long each move stays up before a computer player's next, in milliseconds. |
| `park` | [`GamePark`](#gamepark) | yes |  | The park it is played in; get_board has its spaces. |
| `paused` | boolean | yes |  | Whether the game is paused: nobody can move until someone resumes. |
| `practice` | boolean | yes |  | A practice table: its yes or no answers are not kept. |
| `requests` | array of [`SeatRequest`](#seatrequest) | yes |  | People asking to take a computer player's seat; the host answers with answer_seat_request. |
| `rev` | integer | yes |  | Goes up with every change to the table. |
| `rules` | [`GameRules`](#gamerules) | yes |  | The rules it is played by: standard (2006) or classic (1990). |
| `seats` | array of [`GameSeat`](#gameseat) | yes |  |  |
| `status` | [`GameStatus`](#gamestatus) | yes |  |  |
| `undo_all` | boolean | yes |  | Whether everyone seated may undo, not only the host. |
| `updated_at` | string (date-time) | yes |  |  |

### GameBoardName

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `id` | [`GamePark`](#gamepark) | yes |  |  |
| `name` | string | yes |  |  |

### GameMessage

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `at` | string (date-time) | yes |  |  |
| `deleted` | boolean | yes |  |  |
| `edited` | boolean | yes |  |  |
| `name` | string | yes |  |  |
| `seq` | integer | yes |  | Its number at this table; higher is newer. |
| `text` | string | yes |  | Empty when it was deleted. |
| `user_id` | integer | yes |  |  |

### GamePark

String.

### GameRules

String.

### GameScenery

String.

### GameSeat

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `bot` | boolean | yes |  |  |
| `character` | string | yes |  | snail, toad, robin, beetle, hedgehog or newt; no two at a table are alike. |
| `human` | integer or null | yes |  | The person this seat belongs to while a bot plays it for them, or null. |
| `level` | string | yes |  | How well a bot plays: easy, normal or hard. Empty for a person. |
| `name` | string | yes |  |  |
| `user_id` | integer | yes |  |  |

### GameSitting

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `bot` | boolean | yes |  |  |
| `character` | string | yes |  |  |
| `name` | string | yes |  |  |
| `user_id` | integer | yes |  |  |

### GameSpace

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `at` | integer | yes |  | Its place in walking order, from 0. |
| `group` | integer or null | yes |  | The pair a stall belongs to, from 0; null for anything else. |
| `image` | string | yes |  | Its picture: art:<name> for one the page draws, else an address. |
| `kind` | string | yes |  | gate, stall, tram, show, meadow, puddle, well or surprise. |
| `name` | string | yes |  |  |
| `price` | integer | yes |  | What it costs to buy or visit: a stall, a show or the puddle. 0 for anything else. |

### GameStatus

String.

### GameStep

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `at` | string (date-time) | yes |  |  |
| `log` | array of object | yes |  |  |
| `log[].args` | any | yes |  | The details, by kind: amounts, spaces by their place in the park and seats. |
| `log[].kind` | string | yes |  | started, rolled, moved, pocket_money, bought, passed_up, too_dear, short, paid_rent, own_stall, no_signs, show, puddle, well, card, free_stall, card_void, again, broke, closing, finished, ended, undo, redo, back, late, restarted, seat_bot, seat_person, seat_taken, auto_on or auto_off. |
| `log[].n` | integer | yes |  |  |
| `log[].seat` | integer or null | yes |  | The seat that did it, or null for the table. |
| `log[].text` | string | no |  | The line in words, with the names of the spaces. Only MCP tools send it. |
| `log[].v` | integer | yes |  | The version of the game this line's move made. |
| `version` | integer | yes |  |  |

### GameView

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `choices` | array of integer | yes |  | Where the free stall being placed may go. |
| `closing` | integer | yes |  | The park closes after this many rounds and the richest player wins; 0 never closes. |
| `legal` | object | yes |  |  |
| `legal.buy` | boolean | yes |  | Whether you may buy the stall you stand on, or pass. |
| `legal.place` | array of integer | yes |  | The spaces your free stall may go on; send one with the place action. |
| `legal.roll` | boolean | yes |  |  |
| `log` | array of object | yes |  |  |
| `log[].args` | any | yes |  | The details, by kind: amounts, spaces by their place in the park and seats. |
| `log[].kind` | string | yes |  | started, rolled, moved, pocket_money, bought, passed_up, too_dear, short, paid_rent, own_stall, no_signs, show, puddle, well, card, free_stall, card_void, again, broke, closing, finished, ended, undo, redo, back, late, restarted, seat_bot, seat_person, seat_taken, auto_on or auto_off. |
| `log[].n` | integer | yes |  |  |
| `log[].seat` | integer or null | yes |  | The seat that did it, or null for the table. |
| `log[].text` | string | no |  | The line in words, with the names of the spaces. Only MCP tools send it. |
| `log[].v` | integer | yes |  | The version of the game this line's move made. |
| `owners` | array of integer or null | yes |  | The seat that owns each space of the park, or null. |
| `park` | [`GamePark`](#gamepark) | yes |  | The park it is played in; get_board has its spaces. |
| `phase` | string | yes | one of `roll`, `choose`, `buy`, `finished` |  |
| `players` | array of object | yes |  |  |
| `players[].at` | integer | yes |  | The space they stand on, by its place in the park. |
| `players[].auto` | boolean | yes |  | Whether the computer is playing this person's seat for them. |
| `players[].bot` | boolean | yes |  |  |
| `players[].cash` | integer | yes |  |  |
| `players[].character` | string | yes |  |  |
| `players[].level` | string | yes |  | How well a bot plays: easy, normal or hard. Empty for a person. |
| `players[].name` | string | yes |  |  |
| `players[].signs` | integer | yes |  | Signs they have left to put up. |
| `players[].space` | string | no |  | That space's name. Only MCP tools send it. |
| `players[].user_id` | integer | yes |  |  |
| `round` | integer | yes |  | How many rounds have begun. |
| `rules` | [`GameRules`](#gamerules) | yes |  | The rules it is played by: standard (2006) or classic (1990). |
| `stalls` | array of object | no |  | The stalls somebody has, by name. Only MCP tools send it. |
| `stalls[].name` | string | yes |  |  |
| `stalls[].owner` | integer or null | yes |  | The seat that has it, or null for nobody. |
| `stalls[].owner_name` | string or null | yes |  |  |
| `stalls[].space` | integer | yes |  |  |
| `turn` | integer | yes |  |  |
| `version` | integer | yes |  |  |
| `well` | integer | yes |  | Money in the wishing well, for whoever lands on it. Always 0 in the standard rules. |
| `winners` | array of integer | yes |  | The seats that won, once the game is finished: more than one when they tie. |
| `you` | integer or null | yes |  | Your seat, or null when you are watching. |

### IPNames

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `names` | array of object | yes |  |  |
| `names[].created_at` | string (date-time) | yes |  |  |
| `names[].name` | string | yes |  |  |
| `names[].target` | string | yes |  |  |

### Instance

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `accounts` | integer or null | yes |  | Accounts in the instance, its owner seat left out. null when it is not active. |
| `archived_at` | string (date-time) or null | yes |  |  |
| `auth_overrides` | object | yes |  |  |
| `auth_overrides.api_keys_off` | boolean | no |  |  |
| `auth_overrides.invite_links_off` | boolean | no |  |  |
| `auth_overrides.passwords_off` | boolean | no |  |  |
| `created_at` | string (date-time) | yes |  |  |
| `iid` | string | yes |  |  |
| `limits` | object | yes |  |  |
| `limits.max_accounts` | integer | yes | at least 0 | Accounts allowed. 0 uses the server's default. |
| `limits.requests_per_minute` | integer | yes | at least 0 | Requests per minute. 0 uses the server's default. |
| `limits.storage_bytes` | integer | yes | at least 0 | File bytes allowed. 0 uses the server's default. |
| `name` | string | yes |  |  |
| `status` | string | yes |  |  |

### InviteLink

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `created_by` | integer | yes |  |  |
| `created_by_name` | string | no |  |  |
| `expires_at` | string (date-time) | yes |  |  |
| `id` | string | yes |  |  |
| `label` | string | yes |  |  |
| `live` | boolean | yes |  |  |
| `max_uses` | integer | yes |  |  |
| `remaining` | integer | yes |  |  |
| `revoked` | boolean | yes |  |  |
| `role` | string | yes | one of `user`, `viewer` | The role each person who joins gets. |
| `used` | integer | yes |  |  |

### Job

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `interrupted` | boolean | yes |  |  |
| `interval_seconds` | integer | yes |  |  |
| `last_error` | string | no |  |  |
| `last_finished` | string (date-time) | no |  |  |
| `last_note` | string | no |  |  |
| `last_ok` | boolean or null | no |  |  |
| `last_started` | string (date-time) | no |  |  |
| `name` | string | yes |  |  |
| `next_due` | string (date-time) | yes |  |  |
| `running` | boolean | yes |  |  |
| `runs` | integer | yes |  |  |

### Joined

One of these:

1. An object:

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `display_name` | string | yes |  |  |
| `ok` | boolean | yes |  |  |

2. An object:

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `challenge` | string | yes |  |  |
| `two_factor` | boolean | yes |  |  |

### LogDay

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `date` | string | yes |  |  |
| `entries` | array of object | yes |  |  |
| `next` | integer or null | yes |  |  |

### LogDays

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `days` | array of object | yes |  |  |
| `dropped` | integer | yes |  |  |
| `settings` | object or null | yes |  | config.yaml's logs settings, for the owner only; null for an instance admin. |
| `total_bytes` | integer | yes |  |  |

### LoginLink

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `created_at` | string (date-time) | yes |  |  |
| `expires_at` | string (date-time) or null | yes |  | null when it never expires. |
| `last_used_at` | string (date-time) or null | yes |  |  |
| `max_uses` | integer | yes |  | Sign-ins it allows. 0 when unlimited. |
| `unlimited` | boolean | yes |  |  |
| `uses` | integer | yes |  | Sign-ins so far. |

### Maintenance

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `code` | string | yes | one of `maintenance` |  |
| `error` | string | yes |  |  |
| `maintenance` | string | yes | one of `read_only`, `full` |  |

### Me

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `account_role` | string | yes | one of `instance_admin`, `admin`, `user`, `viewer` |  |
| `announcement` | string | yes |  | server.announcement. Empty when there is none. |
| `api_doc_url` | string | yes |  | Where to read the API reference as a page for people: config/api.md in app.repo, or /docs/api when there is no repo. |
| `api_key_id` | string | no |  | API keys only. |
| `api_key_name` | string | no |  | API keys only. |
| `api_keys_enabled` | boolean | yes |  |  |
| `auth` | string | yes |  |  |
| `authenticated` | boolean | yes |  |  |
| `capabilities` | array of string | yes |  | The optional parts of that contract this app has on now: viewer_role, account_expiry, key_minting, invite_links, key_sign_in, service_accounts, key_grants, error_codes, key_rotation, admin_sessions, owner_sign_in, user_theme, instances, instance_admin_sign_in, user_data_copy, view_links, user_data_mirror, account_transfer, account_move. |
| `contract` | integer | yes |  | Which version of the portal contract this app speaks: the Portal contract section of the webserver skills' SKILL.md. |
| `csrf_token` | string | no |  | Browser sessions only. |
| `description` | string | yes |  | app.description. Empty when there is none. |
| `display_name` | string | yes |  |  |
| `files_enabled` | boolean | yes |  | files.enabled: whether the Files screen and routes are on. |
| `has_password` | boolean | yes |  |  |
| `has_pin` | boolean | yes |  |  |
| `id` | integer | yes |  |  |
| `instance` | object or null | no |  | The instance this credential belongs to. Absent in control. |
| `instance.id` | string | yes |  |  |
| `instance.name` | string | no |  | The owner's name for it: for the owner only. |
| `invite_links_enabled` | boolean | yes |  | Whether invite links are on. |
| `is_owner` | boolean | yes |  |  |
| `key` | [`MeKey`](#mekey) | no |  | API keys only: what this key may do. |
| `kind` | string | yes | one of `person`, `service`, `owner` | person, or service for an account that only has API keys and is never signed into (ProjectPortal's own). |
| `login_link` | [`LoginLink`](#loginlink) or null | yes |  | Your own live login link, or null. |
| `logs_enabled` | boolean | yes |  |  |
| `logs_ui_clicks` | boolean | yes |  |  |
| `maintenance` | string | yes | one of `none`, `read_only`, `full` |  |
| `may_mint_keys` | boolean | no |  | API keys only: whether this key may make keys for other accounts. |
| `mcp_doc_url` | string | yes |  | Where to read the MCP tools as a page for people: config/mcp.md in app.repo, or /docs/mcp when there is no repo. |
| `mcp_enabled` | boolean | yes |  | server.mcp: whether POST /mcp answers. |
| `mcp_url` | string | yes |  | Where to read the MCP reference: config/mcp.json in app.repo, or /api/mcp.json when there is no repo. Only with server.mcp on. |
| `openapi_url` | string | yes |  | Where to read this API's reference: config/api.json in app.repo, or /api/api.json when there is no repo. |
| `owner` | boolean | yes |  | Whether this is the owner's account: the same as is_owner, under portal contract v3's name. |
| `password_blocked` | boolean | yes |  |  |
| `passwords_enabled` | boolean | yes |  |  |
| `play` | [`PlaySettings`](#playsettings) | yes |  | How the table looks, moves and sounds for you. |
| `repo` | string | yes |  | app.repo without a trailing / or .git: where the source lives. Empty when it is not set. |
| `role` | string | yes | one of `instance_admin`, `admin`, `user`, `viewer` | The effective role: never higher than an API key's own. A viewer may read, and change nothing. |
| `scope` | string | yes |  | c for the owner's control session, else the id of the instance this credential belongs to. |
| `shortcuts` | map of string | yes |  | The keyboard shortcuts you changed, by action. Mod is Cmd on a Mac and Ctrl elsewhere. |
| `show_about` | boolean | yes |  | app.show_about: whether the menu has About. |
| `skill` | string | no |  | The webserver skill this app was scaffolded from (go-webserver or python-webserver), from its .skill-origin.yaml. Absent when that is not known. |
| `skill_commit` | string | no |  | The skill's commit this app was scaffolded from or last upgraded to, from its .skill-origin.yaml. Absent when that is not known. |
| `theme_id` | string | yes |  | The theme you use. Empty: the first. |
| `themes` | array of [`Theme`](#theme) or null | yes |  | Your themes (see the Theme schema): your own list, else the app's defaults, else null for the built-in ones. |
| `themes_builtins` | integer | yes |  | Which built-in themes that list has seen (see builtins on POST /api/account/themes). |
| `themes_custom` | boolean | yes |  | Whether you have your own list rather than following the defaults. |
| `two_factor` | boolean | yes |  |  |
| `two_factor_enabled` | boolean | yes |  |  |
| `username` | string | yes |  |  |
| `version` | string | yes |  | The running build. dev when none was stamped. |
| `viewing` | object or null | no |  | Only for a browser opened through a view link: this account is being shown read-only to whoever holds the link. |
| `viewing.label` | string | yes |  |  |
| `viewing.link_id` | string | yes |  |  |
| `viewing.show_banner` | boolean | yes |  |  |
| `webhooks_enabled` | boolean | yes |  | webhooks.enabled: whether webhooks are sent. |

### MeKey

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `expires_at` | string (date-time) | no |  | When the key stops working. Absent when it never does. |
| `id` | string | yes |  |  |
| `may_mint_keys` | boolean | yes |  | Whether this key may make keys for other accounts. |
| `may_sign_in` | boolean | yes |  | Whether this key may make a login link for its own account. |
| `name` | string | yes |  |  |
| `role` | string | yes | one of `admin`, `user`, `viewer` | The key's own role. The role it acts with is the lower of this and the account's. |

### Member

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `display_name` | string | yes |  |  |
| `id` | integer | yes |  |  |

### Mirror

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `created_at` | string (date-time) | yes |  |  |
| `created_by` | integer | yes |  |  |
| `from_user_id` | integer | yes |  |  |
| `id` | integer | yes |  |  |
| `last_error` | string | yes |  |  |
| `last_report` | array of [`MirrorPart`](#mirrorpart) | yes |  |  |
| `last_sync_at` | string (date-time) or null | yes |  |  |
| `not_mirrored` | array of [`UserDataNotCopied`](#userdatanotcopied) | yes |  |  |
| `on_name_clash` | string | yes |  |  |
| `settings` | boolean | yes |  | It mirrors the accounts' settings, and none of their records. |
| `to_user_id` | integer | yes |  |  |
| `two_way` | boolean | yes |  |  |

### MirrorPart

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `conflicts` | integer | yes |  | Two-way: records changed on both sides; the later change won. |
| `copied` | integer | yes |  | New records copied to the other side. |
| `deleted` | integer | yes |  | Copies deleted because their record was. |
| `name` | string | yes |  |  |
| `skipped` | integer | yes |  | Records left out: a name clash under skip, or one the part could not copy now. |
| `updated` | integer | yes |  | Copies brought up to date. |

### NewAPIKey

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `agent_key` | boolean | yes |  | A short-lived key another key made for itself (POST /api/keys/self/mint), usually an agent on MCP. |
| `created_at` | string (date-time) | yes |  |  |
| `created_by` | integer | no |  | The admin who made this key for its owner. Absent if the owner made it. |
| `created_by_name` | string | no |  |  |
| `credential` | string | yes |  | Shown in this response only, and never recoverable. |
| `display_name` | string | no |  | The key's owner. On the admin list only. |
| `expired` | boolean | yes |  |  |
| `expires_at` | string (date-time) | no |  |  |
| `id` | string | yes |  |  |
| `last_used_at` | string (date-time) | no |  |  |
| `live` | boolean | yes |  |  |
| `may_mint_keys` | boolean | yes |  | Whether this key may make keys for other accounts. Only the owner, or an instance admin on their own key, switches it on. |
| `may_sign_in` | boolean | yes |  | Whether this key may make a login link for its own account. |
| `minted_by_key` | string | yes |  | The key that made this one, or empty. Revoking that key revokes this one. |
| `name` | string | yes |  |  |
| `revoked` | boolean | yes |  |  |
| `revoked_at` | string (date-time) | no |  |  |
| `role` | string | yes | one of `admin`, `user`, `viewer` |  |
| `user_id` | integer | yes |  |  |

### Person

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `avatar` | [`Avatar`](#avatar) | no |  | Absent when they have not set one: their initials are shown. |
| `display_name` | string | yes |  |  |
| `id` | integer | yes |  |  |

### PlayAccount

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `id` | integer | yes |  |  |
| `name` | string | yes |  | The account's name. Check that it is the player's own. |
| `role` | string | yes | one of `instance_admin`, `admin`, `user`, `viewer` |  |
| `say_names` | array of string | yes |  | Every name to say out loud, the account's own first unless it is turned off. Use any of them. |

### PlaySettings

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `band` | [`BoardBand`](#boardband) | yes |  |  |
| `coins` | boolean | yes |  | Show a coin beside each price. |
| `edges` | [`BoardEdges`](#boardedges) | yes |  |  |
| `ground` | [`BoardGround`](#boardground) | yes |  |  |
| `hide_players` | boolean | yes |  | Leave the players off the bar across the top; the side panel still lists them. |
| `middle` | [`BoardMiddle`](#boardmiddle) | yes |  |  |
| `motion` | [`BoardMotion`](#boardmotion) | yes |  |  |
| `names` | boolean | yes |  | Show the names on the spaces where there is room. |
| `other_pictures` | boolean | yes |  | Show pictures on all the other spaces. |
| `prices` | boolean | yes |  | Show what each space costs. |
| `property_pictures` | boolean | yes |  | Show pictures on the spaces somebody can own as part of a pair. |
| `shape` | [`BoardShape`](#boardshape) | yes |  |  |
| `sound` | boolean | yes |  | Play sound effects. |
| `symbols` | boolean | yes |  | Show each pair's symbol on its color. |
| `tints` | boolean | yes |  | Give the special spaces, such as the corners, a color of their own. |
| `upright_top` | boolean | yes |  | With the color toward the middle, keep what is on the top row upright instead of upside down. |

### PlayTable

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `id` | string | yes |  |  |
| `name` | string | yes |  |  |
| `paused` | boolean | yes |  |  |
| `players` | array of string | yes |  | Who plays, in order. |
| `practice` | boolean | yes |  | A practice table: its answers are not kept. |

### PortalAccount

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `display_name` | string | yes |  |  |
| `id` | integer | yes |  |  |
| `keys` | array of [`APIKey`](#apikey) | yes |  | Its live keys, newest first. |
| `signs_in_owner` | boolean | yes |  | Whether it may sign you, the owner, in (owner_sign_in). |

### PruneResult

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `bytes_after` | integer | yes |  |  |
| `bytes_before` | integer | yes |  |  |
| `compressed` | integer | yes |  |  |
| `deleted` | integer | yes |  |  |

### Revoked

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `api_keys` | integer | yes |  |  |
| `login_links` | integer | yes |  |  |
| `passwords` | integer | yes |  |  |
| `sessions` | integer | yes |  |  |

### RotatedKey

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `credential` | string | yes |  | The key's new credential, shown in this response only. The old one stopped working. |

### SeatRequest

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `name` | string | yes |  |  |
| `seat` | integer | yes |  | The seat they asked for, counted from 0. |
| `user_id` | integer | yes |  |  |

### Session

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `created_at` | string (date-time) | yes |  |  |
| `current` | boolean | yes |  |  |
| `expires_at` | string (date-time) | yes |  |  |
| `id` | string | yes |  |  |
| `ip` | string | no |  |  |
| `ip_name` | string | no |  | What the owner calls this address on the Logs screen. The owner's own list only. |
| `label` | string | no |  | The name you gave this device. |
| `last_seen_at` | string (date-time) | no |  |  |
| `user_agent` | string | no |  |  |

### SettingsResult

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `applied` | array of string or null | yes |  |  |
| `changes` | array of object or null | yes |  |  |
| `restart` | array of string or null | yes |  |  |
| `scripts` | array of string or null | yes |  |  |
| `unchanged` | array of string or null | yes |  |  |
| `version` | string | yes |  |  |

### SettingsSnapshot

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `error` | object or null | yes |  |  |
| `error.at` | string (date-time) | yes |  |  |
| `error.message` | string | yes |  |  |
| `error.origin` | string | yes |  |  |
| `file` | string | yes |  |  |
| `in_container` | boolean | yes |  |  |
| `secret_file` | string | yes |  |  |
| `sections` | array of object | yes |  |  |
| `sections[].help` | string | yes |  |  |
| `sections[].keys` | array of object | yes |  |  |
| `sections[].keys[].apply` | string | yes |  |  |
| `sections[].keys[].default` | any | yes |  |  |
| `sections[].keys[].file_only` | boolean | yes |  | A path: change it in config.yaml, never here. |
| `sections[].keys[].help` | string | yes |  |  |
| `sections[].keys[].in_file` | boolean | yes |  |  |
| `sections[].keys[].key` | string | yes |  |  |
| `sections[].keys[].locked` | boolean | yes |  |  |
| `sections[].keys[].name` | string | yes |  |  |
| `sections[].keys[].pending_restart` | boolean | yes |  |  |
| `sections[].keys[].running` | any | yes |  |  |
| `sections[].keys[].type` | string | yes |  |  |
| `sections[].keys[].value` | any | yes |  |  |
| `sections[].name` | string | yes |  |  |
| `stale` | boolean | yes |  |  |
| `version` | string | yes |  | Send it back when saving: a changed file is refused with a 409. |
| `writable` | boolean | yes |  |  |

### SignIn

One of these:

1. An object:

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `ok` | boolean | yes |  |  |

2. An object:

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `challenge` | string | yes |  |  |
| `two_factor` | boolean | yes |  |  |

### SilenceAfter

String.

### SilenceDoes

String.

### SilenceEntry

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `at` | string (date-time) | yes |  |  |
| `does` | [`SilenceDoes`](#silencedoes) or null | yes |  |  |
| `event` | [`SilenceEvent`](#silenceevent) | yes |  |  |
| `game` | string | yes |  | The table. |
| `kind` | string | yes |  | roll, buy or place. |
| `seconds` | integer | yes |  | How long the silence before it was, or how long the sound held, in seconds. |

### SilenceEvent

String.

### SilencePlan

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `backup` | boolean | yes |  | Whether the open game page asks by itself when the agent has gone quiet. |
| `hold_seconds` | integer | yes |  | How many seconds a sound may hold back the next ask. |
| `long_does` | [`SilenceAfter`](#silenceafter) | yes |  |  |
| `long_every_seconds` | integer | yes |  | How many seconds apart the asks are in a long silence. |
| `long_minutes` | integer | yes |  | After this many minutes it is a long silence, and the helper sees a note. |
| `preset` | [`SilencePreset`](#silencepreset) | yes |  |  |
| `repeat_seconds` | integer | yes |  | After the last step, the steps from the second one on come round again, this many seconds apart. |
| `steps` | array of [`SilenceStep`](#silencestep) | yes |  | What it does, one after the other. |

### SilencePreset

String.

### SilencePrompt

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `after_ms` | integer | yes |  | How long the silence lasts before it, in milliseconds. |
| `does` | [`SilenceDoes`](#silencedoes) | yes |  |  |
| `prompts_yes` | boolean | yes |  |  |
| `text` | string | yes |  | What to say, or empty for a note. |

### SilencePrompts

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `backup` | boolean | yes |  |  |
| `heard` | array of string | yes |  | For a live call: what to say once repeated words that were no answer are over. Each has the question that is open, and for rolling may end with a reminder to say yes. |
| `heard_prompts_yes` | boolean | yes |  | Whether heard has "say yes" in it. |
| `hold_ms` | integer | yes |  |  |
| `long_does` | [`SilenceAfter`](#silenceafter) | yes |  |  |
| `long_every_ms` | integer | yes |  |  |
| `long_ms` | integer | yes |  |  |
| `repeat` | array of [`SilencePrompt`](#silenceprompt) | yes |  | These come round after the steps. |
| `steps` | array of [`SilencePrompt`](#silenceprompt) | yes |  |  |

### SilenceState

String.

### SilenceStep

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `after_seconds` | integer or null | yes |  | How long the silence lasts before it, in seconds, 3 to 300. Null is the usual time to answer. |
| `does` | [`SilenceDoes`](#silencedoes) | yes |  |  |
| `words` | string | yes |  | What to say in place of the game's own words, up to 160 characters, or empty. {name} is the player. Without a question in it, the open question follows. |

### Theme

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `accent` | string | yes |  | The main color: what you can press. |
| `background` | string | no |  | The page. Left out: the mode's own. |
| `button` | object or null | no |  | How the theme's buttons look. A choice left out is the default (rounded, normal, raised, normal). |
| `button.case` | string | no | one of `normal`, `upper` |  |
| `button.depth` | string | no | one of `flat`, `raised`, `glossy` |  |
| `button.shape` | string | no | one of `square`, `soft`, `rounded`, `pill` |  |
| `button.weight` | string | no | one of `normal`, `medium`, `bold` |  |
| `dark` | object or null | no |  | A light theme's colors for dark mode, kept while it is light. Switching the theme to dark swaps them in. A light theme's light (or a dark theme's dark) is dropped. |
| `dark.accent` | string | yes |  | The main color: what you can press. |
| `dark.background` | string | no |  | The page. Left out: the mode's own. |
| `dark.overrides` | map of string | no |  | Worked-out colors replaced by name: text, accent, accentFg, accentText, second, secondFg, secondText, link, navLink, background, surface, nested, chrome, bar (the bar across the top), barText, info, infoBorder, border, rowOdd and rowEven (alternating table rows), and for each button variant V (Secondary, Success, Danger, Warning, Info, Light, Dark) btnV, btnVFg and btnVText. Leaving one out puts the readable color back. |
| `dark.second` | string | yes |  | Says where you are: active nav item, headings, info. |
| `dark.surface` | string | no |  | Cards. Left out: the mode's own. |
| `id` | string | yes |  | Lower-case letters, digits, - and _, up to 32. |
| `light` | object or null | no |  | A dark theme's colors for light mode, kept while it is dark. Switching the theme to light swaps them in. |
| `light.accent` | string | yes |  | The main color: what you can press. |
| `light.background` | string | no |  | The page. Left out: the mode's own. |
| `light.overrides` | map of string | no |  | Worked-out colors replaced by name: text, accent, accentFg, accentText, second, secondFg, secondText, link, navLink, background, surface, nested, chrome, bar (the bar across the top), barText, info, infoBorder, border, rowOdd and rowEven (alternating table rows), and for each button variant V (Secondary, Success, Danger, Warning, Info, Light, Dark) btnV, btnVFg and btnVText. Leaving one out puts the readable color back. |
| `light.second` | string | yes |  | Says where you are: active nav item, headings, info. |
| `light.surface` | string | no |  | Cards. Left out: the mode's own. |
| `mode` | string | yes | one of `light`, `dark` |  |
| `name` | string | yes |  | 1 to 60 characters. |
| `overrides` | map of string | no |  | Worked-out colors replaced by name: text, accent, accentFg, accentText, second, secondFg, secondText, link, navLink, background, surface, nested, chrome, bar (the bar across the top), barText, info, infoBorder, border, rowOdd and rowEven (alternating table rows), and for each button variant V (Secondary, Success, Danger, Warning, Info, Light, Dark) btnV, btnVFg and btnVText. Leaving one out puts the readable color back. |
| `second` | string | yes |  | Says where you are: active nav item, headings, info. |
| `surface` | string | no |  | Cards. Left out: the mode's own. |

### TransferPart

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `clashes` | array of string | yes |  | The bundle's names the account already had, at most 50; the counts cover the rest. |
| `imported` | integer | yes |  | Records imported as new ones. |
| `merged` | integer | yes |  | Records whose items went into the account's record of the same name (on_name_clash merge). |
| `name` | string | yes |  | The part: a kind of record, as the app registered it. |
| `skipped` | integer | yes |  | Records not imported: a name clash under skip, what the account already had of its own, or a file whose bytes the bundle does not hold. |

### User

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `created_at` | string (date-time) | yes |  |  |
| `disabled` | boolean | yes |  | Switched off, or its expiry has passed. |
| `display_name` | string | yes |  |  |
| `expired` | boolean | yes |  | Whether expires_at has passed. |
| `expires_at` | string (date-time) or null | yes |  | When the account stops working, or null for never. |
| `has_password` | boolean | yes |  |  |
| `id` | integer | yes |  |  |
| `kind` | string | yes | one of `person`, `service`, `owner` | person; service for an account with API keys only (ProjectPortal's own); owner for the owner's own account in an instance. |
| `login_link` | [`LoginLink`](#loginlink) or null | yes |  | The account's live login link, or null. |
| `owner` | boolean | yes |  |  |
| `password_blocked` | boolean | yes |  |  |
| `role` | string | yes | one of `instance_admin`, `admin`, `user`, `viewer` |  |
| `two_factor` | boolean | yes |  |  |
| `username` | string | yes |  | Empty until a password is set. |

### UserDataNotCopied

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `name` | string | yes |  |  |
| `reason` | string | yes |  |  |

### UserDataPart

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `clashes` | array of string | yes |  | The source's names the target already had, at most 50; the counts cover the rest. |
| `copied` | integer | yes |  | Records copied as new ones. |
| `merged` | integer | yes |  | Records whose items went into the target's record of the same name (on_name_clash merge). |
| `name` | string | yes |  | The part: a kind of record, as the app registered it. |
| `skipped` | integer | yes |  | Records not copied: a name clash under skip, or what the target already had of its own. |

### ViewLink

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `auto_open` | boolean | yes |  | Whether the view opens without the visitor pressing Open view. |
| `created_at` | string (date-time) | yes |  |  |
| `created_by` | integer | yes |  | Who made it: the account itself, or an admin. |
| `expires_at` | string (date-time) or null | yes |  | null when it never expires. |
| `id` | string | yes |  |  |
| `label` | string | yes |  |  |
| `last_used_at` | string (date-time) or null | yes |  |  |
| `live` | boolean | yes |  | Whether it still opens the account: not revoked, expired or used up. |
| `max_uses` | integer | yes |  | Visits it allows. 0 when unlimited. |
| `revoked_at` | string (date-time) or null | yes |  |  |
| `show_banner` | boolean | yes |  | Whether the visitor sees a banner saying this is a read-only view. |
| `user_id` | integer | yes |  |  |
| `uses` | integer | yes |  | Visits so far. |

### VoiceAnswer

String.

### VoiceAsk

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `prompts_yes` | boolean | yes |  | Whether it has "say yes" in it. Send prompted with a yes that came after it. |
| `style` | [`VoiceManner`](#voicemanner) | yes |  | ask, lead, remind or cheer. |
| `text` | string | yes |  |  |

### VoiceDay

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `by_assistant` | integer | yes |  | Of the answers, how many an assistant reported. |
| `date` | string | yes |  | The day, as YYYY-MM-DD. |
| `late` | integer | yes |  | Answers that came after the game had moved on. They are not in yes or no. |
| `longest_answer_ms` | integer or null | yes |  | The longest time to answer, in milliseconds. |
| `no` | integer | yes |  |  |
| `prompted` | integer | yes |  | Of the yes answers, how many came after a question with "say yes" in it. They show that the player tried, and not always that they chose. |
| `questions` | integer | yes |  |  |
| `silences` | integer | yes |  | Choices nothing was said about, so the game made the default move. |
| `usual_answer_ms` | integer or null | yes |  | The usual time to answer, in milliseconds, or null when none was measured. |
| `yes` | integer | yes |  |  |

### VoiceEncouragement

String.

### VoiceEnergy

String.

### VoiceGameChange

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `change` | [`VoiceStyleChange`](#voicestylechange) | yes |  | What is different there. The rest is as in style. |
| `game_id` | string | yes |  |  |

### VoiceHeard

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `answer` | [`VoiceAnswer`](#voiceanswer) | yes |  |  |
| `at` | string (date-time) | yes |  |  |
| `heard` | string | yes |  | What the agent heard, or empty when it did not say. |
| `how` | [`VoiceHow`](#voicehow) or null | yes |  | How the answer came, or null when it is not known. |
| `kind` | string | yes |  | roll, buy or place. |
| `prompted` | boolean | yes |  | Whether the question before it had "say yes" in it. |

### VoiceHow

String.

### VoiceLine

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `line` | integer | yes |  | The number of the log's line. |
| `text` | string | yes |  |  |
| `version` | integer | yes |  | The version of the move. |

### VoiceManner

String.

### VoiceMode

String.

### VoiceNarration

String.

### VoicePace

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `asks` | integer | yes |  | How many times one choice is asked about before the game makes the default move: 1 to 3, or 0 for until the player answers. |
| `mode` | [`VoiceMode`](#voicemode) | yes |  | How the game asks right now. wait_ms and asks already follow it. |
| `speech_rate` | number | yes |  | How fast the voice speaks; 0.9 is normal. |
| `wait_ms` | integer | yes |  | How long to wait for an answer after a question, in milliseconds. |

### VoicePlayer

String.

### VoiceQuestion

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `ask` | string | yes |  |  |
| `move` | string | yes |  | The move a yes makes: roll, buy, or place_ and a space. Send it back with the answer. |
| `other_asks` | array of [`VoiceAsk`](#voiceask) | yes |  | The same question in other words, for the later asks. |
| `prompts_yes` | boolean | yes |  | Whether ask has "say yes" in it. Send prompted with a yes that came after it. |
| `reason` | string | yes |  | A short reason, for a later ask, or empty. |
| `style` | [`VoiceManner`](#voicemanner) | yes |  | How ask is put: ask, lead, remind or cheer. |

### VoiceRollNo

String.

### VoiceScreen

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `moving` | boolean | yes |  | Whether something on it is still moving. |
| `state` | [`VoiceScreenState`](#voicescreenstate) | yes |  |  |
| `version` | integer or null | yes |  | The last version the page has shown, or null with no page. |

### VoiceScreenState

String.

### VoiceSettle

String.

### VoiceShowing

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `in_ms` | integer | yes |  | How long from now until the player can see it, in milliseconds. An estimate. |
| `text` | string | yes |  | What to say about it. |

### VoiceState

String.

### VoiceStep

String.

### VoiceStyle

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `ask_place_words` | string | yes |  | The question about a free stall, or empty for the game's own. |
| `ask_roll_words` | string | yes |  | The question about rolling, or empty for the game's own. |
| `encouragement` | [`VoiceEncouragement`](#voiceencouragement) | yes |  |  |
| `energy` | [`VoiceEnergy`](#voiceenergy) | yes |  |  |
| `hello` | string | yes |  | The hello before a question, or empty for the game's own. |
| `narration` | [`VoiceNarration`](#voicenarration) | yes |  | How much is told of the game. simple decides only how long the sentences are. |
| `nicknames` | array of string | yes |  | Other names the player goes by. The game takes turns with them, one for each turn. |
| `player` | [`VoicePlayer`](#voiceplayer) | yes |  |  |
| `praise` | string | yes |  | What the game says to an answer, or empty for the game's own. |
| `roll_no` | [`VoiceRollNo`](#voicerollno) | yes |  |  |
| `say_account_name` | boolean | yes |  | Whether the account's own name takes turns with the nicknames. Without a nickname it is always said. |
| `simple` | boolean | yes |  | Very short sentences, one fact at a time. |
| `style` | [`VoiceManner`](#voicemanner) | yes |  | How questions are put. A real choice, such as where a free stall goes, is always a plain question. |

### VoiceStyleChange

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `ask_place_words` | string | no | at most 160 characters | The question about a free stall, such as "{name}, do you want the {space}?", up to 160 characters. It must have {space} in it. Empty goes back to the game's own. |
| `ask_roll_words` | string | no | at most 160 characters | The question about rolling, such as "Want to roll?", up to 160 characters. The hello and "Your turn!" come before it, unless it has {name} in it. Empty goes back to the game's own. |
| `encouragement` | [`VoiceEncouragement`](#voiceencouragement) | no |  |  |
| `energy` | [`VoiceEnergy`](#voiceenergy) | no |  |  |
| `hello` | string | no | at most 80 characters | The hello before a question, such as "Hey {name}!", up to 80 characters. Empty goes back to the game's own. |
| `narration` | [`VoiceNarration`](#voicenarration) | no |  | How much is told of the game: lively tells every step of every player, short only each roll and what came of it. lively unless it is changed. |
| `nicknames` | array of string | no |  | The whole list of the player's nicknames, up to 10 of up to 40 characters each: other names the game says besides the account's own. To edit or remove one, send the list as it should be. |
| `player` | [`VoicePlayer`](#voiceplayer) | no |  | How the player answers. A new one also sets roll_no: ask_again for repeats, pause for the others. |
| `praise` | string | no | at most 80 characters | What to say to an answer, such as "I heard you!", up to 80 characters. Empty goes back to the game's own. |
| `roll_no` | [`VoiceRollNo`](#voicerollno) | no |  |  |
| `say_account_name` | boolean | no |  | Whether the game says the account's own name too, and not only the nicknames. On unless it is turned off. |
| `simple` | boolean | no |  | Very short sentences, one fact at a time. On unless it is turned off. |
| `style` | [`VoiceManner`](#voicemanner) | no |  | How questions are put: ask, lead, remind, cheer, or mix for a different one each time. |

### VoiceSync

String.

### VoiceTalker

String.

### VoiceTone

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `encouragement` | [`VoiceEncouragement`](#voiceencouragement) | yes |  |  |
| `energy` | [`VoiceEnergy`](#voiceenergy) | yes |  |  |
| `narration` | [`VoiceNarration`](#voicenarration) | yes |  | How much to tell of the game: lively, every step with your own small comments, or short. |
| `player` | [`VoicePlayer`](#voiceplayer) | yes |  |  |
| `roll_no` | [`VoiceRollNo`](#voicerollno) | yes |  |  |
| `simple` | boolean | yes |  | Very short sentences, one fact at a time. |
| `style` | [`VoiceManner`](#voicemanner) | yes |  |  |

### VoiceYou

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `cash` | integer | yes |  |  |
| `name` | string | yes |  | The name to say this turn: the account's own and the nicknames take turns. |
| `space` | string | yes |  | The name of the space they stand on. |
| `stalls` | array of string | yes |  | The names of the stalls they own. |

### Webhook

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `created_at` | string (date-time) | yes |  |  |
| `enabled` | boolean | yes |  |  |
| `events` | array of string | yes |  |  |
| `id` | string | yes |  |  |
| `name` | string | yes |  |  |
| `url` | string | yes |  |  |

### WebhookDelivery

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `attempts` | integer | yes |  |  |
| `created_at` | string (date-time) | yes |  |  |
| `event` | string | yes |  |  |
| `finished_at` | string (date-time) | no |  |  |
| `id` | string | yes |  |  |
| `last_error` | string | no |  |  |
| `last_status` | integer | no |  |  |
| `next_attempt_at` | string (date-time) | yes |  |  |
| `status` | string | yes |  |  |
