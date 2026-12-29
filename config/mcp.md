# Monopoly Junior MCP tools

This file is generated: do not edit it. Change the tools next to their handlers and run `scripts/api_docs.sh`. Every route is in [api.md](api.md).

Every tool POST /mcp offers. Written by scripts/api_docs.sh from the registered tools; do not edit by hand. A key sees the tools its role allows (adminOnly ones need an admin key), and a tool whose feature is switched off answers like one that does not exist. route is the HTTP route the tool stands for, with the same rules; http_only are the routes a key may call that have no tool, and why.

|  |  |
|---|---|
| Endpoint | `POST /mcp` |
| Transport | Streamable HTTP, stateless: one JSON-RPC message per POST, a JSON reply |
| Auth | Authorization: Bearer <API key> |

| Tool | Route | Who | What |
|---|---|---|---|
| [`add_bot`](#add_bot) | [`POST /api/games/{id}/bots/add`](api.md#post-apigamesidbotsadd) | any key | Add a computer player |
| [`admin_cancel_login_link`](#admin_cancel_login_link) | [`POST /api/admin/users/{user_id}/cancel-login-link`](api.md#post-apiadminusersuser_idcancel-login-link) | admin keys | Stop an account's login link working (admin) |
| [`admin_cancel_login_link_bulk`](#admin_cancel_login_link_bulk) | [`POST /api/bulk/admin/users/cancel-login-link`](api.md#post-apibulkadminuserscancel-login-link) | admin keys | Stop an account's login link working, for many at once (admin) |
| [`admin_copy_user_data`](#admin_copy_user_data) | [`POST /api/admin/users/{user_id}/copy-from`](api.md#post-apiadminusersuser_idcopy-from) | admin keys | Copy another account's data into this one (admin) |
| [`admin_create_invite_link`](#admin_create_invite_link) | [`POST /api/admin/invite-links`](api.md#post-apiadmininvite-links) | admin keys | Create an invite link (admin) |
| [`admin_create_mirror`](#admin_create_mirror) | [`POST /api/admin/mirrors`](api.md#post-apiadminmirrors) | admin keys | Mirror one account's data into another (admin) |
| [`admin_create_user`](#admin_create_user) | [`POST /api/admin/users`](api.md#post-apiadminusers) | admin keys | Create an account (admin) |
| [`admin_create_view_link`](#admin_create_view_link) | [`POST /api/admin/users/{user_id}/view-links`](api.md#post-apiadminusersuser_idview-links) | admin keys | Make a view link to an account (admin) |
| [`admin_delete_invite_link`](#admin_delete_invite_link) | [`POST /api/admin/invite-links/{link_id}/delete`](api.md#post-apiadmininvite-linkslink_iddelete) | admin keys | Delete an invite link (admin) |
| [`admin_delete_invite_link_bulk`](#admin_delete_invite_link_bulk) | [`POST /api/bulk/admin/invite-links/delete`](api.md#post-apibulkadmininvite-linksdelete) | admin keys | Delete an invite link, for many at once (admin) |
| [`admin_delete_mirror`](#admin_delete_mirror) | [`POST /api/admin/mirrors/{mirror_id}/delete`](api.md#post-apiadminmirrorsmirror_iddelete) | admin keys | End a mirror (admin) |
| [`admin_delete_user`](#admin_delete_user) | [`POST /api/admin/users/{user_id}/delete`](api.md#post-apiadminusersuser_iddelete) | admin keys | Delete an account (admin) |
| [`admin_delete_user_bulk`](#admin_delete_user_bulk) | [`POST /api/bulk/admin/users/delete`](api.md#post-apibulkadminusersdelete) | admin keys | Delete an account, for many at once (admin) |
| [`admin_get_theme_defaults`](#admin_get_theme_defaults) | [`GET /api/admin/theme-defaults`](api.md#get-apiadmintheme-defaults) | admin keys | Default themes (admin) |
| [`admin_list_files`](#admin_list_files) | [`GET /api/admin/files`](api.md#get-apiadminfiles) | admin keys | List everyone's files (admin) |
| [`admin_list_invite_links`](#admin_list_invite_links) | [`GET /api/admin/invite-links`](api.md#get-apiadmininvite-links) | admin keys | List invite links (admin) |
| [`admin_list_mirrors`](#admin_list_mirrors) | [`GET /api/admin/mirrors`](api.md#get-apiadminmirrors) | admin keys | Mirrors between accounts (admin) |
| [`admin_list_user_sessions`](#admin_list_user_sessions) | [`GET /api/admin/users/{user_id}/sessions`](api.md#get-apiadminusersuser_idsessions) | admin keys | An account's signed-in devices (admin) |
| [`admin_list_users`](#admin_list_users) | [`GET /api/admin/users`](api.md#get-apiadminusers) | admin keys | List users (admin) |
| [`admin_list_view_links`](#admin_list_view_links) | [`GET /api/admin/users/{user_id}/view-links`](api.md#get-apiadminusersuser_idview-links) | admin keys | An account's view links (admin) |
| [`admin_reissue_login`](#admin_reissue_login) | [`POST /api/admin/users/{user_id}/reissue-login`](api.md#post-apiadminusersuser_idreissue-login) | admin keys | A new login link for an account (admin) |
| [`admin_rename_invite_link`](#admin_rename_invite_link) | [`POST /api/admin/invite-links/{link_id}/rename`](api.md#post-apiadmininvite-linkslink_idrename) | admin keys | Rename an invite link (admin) |
| [`admin_rename_user`](#admin_rename_user) | [`POST /api/admin/users/{user_id}/rename`](api.md#post-apiadminusersuser_idrename) | admin keys | Rename someone (admin) |
| [`admin_reset_two_factor`](#admin_reset_two_factor) | [`POST /api/admin/users/{user_id}/reset-two-factor`](api.md#post-apiadminusersuser_idreset-two-factor) | admin keys | Turn off an account's two-factor (admin) |
| [`admin_reset_two_factor_bulk`](#admin_reset_two_factor_bulk) | [`POST /api/bulk/admin/users/reset-two-factor`](api.md#post-apibulkadminusersreset-two-factor) | admin keys | Turn off an account's two-factor, for many at once (admin) |
| [`admin_restore_invite_link`](#admin_restore_invite_link) | [`POST /api/admin/invite-links/{link_id}/restore`](api.md#post-apiadmininvite-linkslink_idrestore) | admin keys | Undo deleting an invite link (admin) |
| [`admin_restore_invite_link_bulk`](#admin_restore_invite_link_bulk) | [`POST /api/bulk/admin/invite-links/restore`](api.md#post-apibulkadmininvite-linksrestore) | admin keys | Undo deleting an invite link, for many at once (admin) |
| [`admin_revoke_access`](#admin_revoke_access) | [`POST /api/admin/users/{user_id}/revoke-access`](api.md#post-apiadminusersuser_idrevoke-access) | admin keys | Revoke a user's access (admin) |
| [`admin_revoke_access_bulk`](#admin_revoke_access_bulk) | [`POST /api/bulk/admin/users/revoke-access`](api.md#post-apibulkadminusersrevoke-access) | admin keys | Revoke a user's access, for many at once (admin) |
| [`admin_revoke_invite_link`](#admin_revoke_invite_link) | [`POST /api/admin/invite-links/{link_id}/revoke`](api.md#post-apiadmininvite-linkslink_idrevoke) | admin keys | Switch off an invite link (admin) |
| [`admin_revoke_invite_link_bulk`](#admin_revoke_invite_link_bulk) | [`POST /api/bulk/admin/invite-links/revoke`](api.md#post-apibulkadmininvite-linksrevoke) | admin keys | Switch off an invite link, for many at once (admin) |
| [`admin_revoke_user_session`](#admin_revoke_user_session) | [`POST /api/admin/users/{user_id}/sessions/{session_id}/revoke`](api.md#post-apiadminusersuser_idsessionssession_idrevoke) | admin keys | Sign out one of an account's devices (admin) |
| [`admin_revoke_user_session_bulk`](#admin_revoke_user_session_bulk) | [`POST /api/bulk/admin/users/sessions/revoke`](api.md#post-apibulkadminuserssessionsrevoke) | admin keys | Sign out one of an account's devices, for many at once (admin) |
| [`admin_revoke_view_link`](#admin_revoke_view_link) | [`POST /api/admin/users/{user_id}/view-links/{link_id}/revoke`](api.md#post-apiadminusersuser_idview-linkslink_idrevoke) | admin keys | Stop an account's view link (admin) |
| [`admin_set_invite_link_limits`](#admin_set_invite_link_limits) | [`POST /api/admin/invite-links/{link_id}/limits`](api.md#post-apiadmininvite-linkslink_idlimits) | admin keys | Change an invite link's places and expiry (admin) |
| [`admin_set_theme_defaults`](#admin_set_theme_defaults) | [`POST /api/admin/theme-defaults`](api.md#post-apiadmintheme-defaults) | admin keys | Replace the default themes (admin) |
| [`admin_set_user_disabled`](#admin_set_user_disabled) | [`POST /api/admin/users/{user_id}/disabled`](api.md#post-apiadminusersuser_iddisabled) | admin keys | Disable or enable a user (admin) |
| [`admin_set_user_disabled_bulk`](#admin_set_user_disabled_bulk) | [`POST /api/bulk/admin/users/disabled`](api.md#post-apibulkadminusersdisabled) | admin keys | Disable or enable a user, for many at once (admin) |
| [`admin_set_user_expiry`](#admin_set_user_expiry) | [`POST /api/admin/users/{user_id}/expiry`](api.md#post-apiadminusersuser_idexpiry) | admin keys | Set when an account expires (admin) |
| [`admin_set_user_role`](#admin_set_user_role) | [`POST /api/admin/users/{user_id}/role`](api.md#post-apiadminusersuser_idrole) | admin keys | Change an account's role (admin) |
| [`admin_set_user_role_bulk`](#admin_set_user_role_bulk) | [`POST /api/bulk/admin/users/role`](api.md#post-apibulkadminusersrole) | admin keys | Change an account's role, for many at once (admin) |
| [`admin_set_user_theme`](#admin_set_user_theme) | [`POST /api/admin/users/{user_id}/theme`](api.md#post-apiadminusersuser_idtheme) | admin keys | Give an account a theme (admin) |
| [`admin_storage`](#admin_storage) | [`GET /api/admin/storage`](api.md#get-apiadminstorage) | admin keys | Storage for everyone (admin) |
| [`admin_switch_on_invite_link`](#admin_switch_on_invite_link) | [`POST /api/admin/invite-links/{link_id}/switch-on`](api.md#post-apiadmininvite-linkslink_idswitch-on) | admin keys | Switch an invite link back on (admin) |
| [`admin_switch_on_invite_link_bulk`](#admin_switch_on_invite_link_bulk) | [`POST /api/bulk/admin/invite-links/switch-on`](api.md#post-apibulkadmininvite-linksswitch-on) | admin keys | Switch an invite link back on, for many at once (admin) |
| [`admin_sync_mirror`](#admin_sync_mirror) | [`POST /api/admin/mirrors/{mirror_id}/sync`](api.md#post-apiadminmirrorsmirror_idsync) | admin keys | Bring a mirror up to date now (admin) |
| [`answer_question`](#answer_question) | [`POST /api/games/{id}/answer`](api.md#post-apigamesidanswer) | any key | Answer the question |
| [`answer_seat_request`](#answer_seat_request) | [`POST /api/games/{id}/seat-request/answer`](api.md#post-apigamesidseat-requestanswer) | any key | Answer a seat request |
| [`cancel_my_login_link`](#cancel_my_login_link) | [`POST /api/account/login-link/cancel`](api.md#post-apiaccountlogin-linkcancel) | any key | Stop your own login link working |
| [`cancel_seat_request`](#cancel_seat_request) | [`POST /api/games/{id}/seat-request/cancel`](api.md#post-apigamesidseat-requestcancel) | any key | Stop asking for a seat |
| [`clear_avatar`](#clear_avatar) | [`POST /api/account/avatar/clear`](api.md#post-apiaccountavatarclear) | any key | Remove your avatar |
| [`create_game`](#create_game) | [`POST /api/games`](api.md#post-apigames) | any key | Open a table |
| [`create_my_login_link`](#create_my_login_link) | [`POST /api/account/login-link`](api.md#post-apiaccountlogin-link) | any key | A login link for yourself |
| [`delete_direct_message`](#delete_direct_message) | [`POST /api/conversations/{user_id}/messages/{seq}/delete`](api.md#post-apiconversationsuser_idmessagesseqdelete) | any key | Delete a direct message |
| [`delete_game`](#delete_game) | [`POST /api/games/{id}/delete`](api.md#post-apigamesiddelete) | any key | Delete a table |
| [`delete_message`](#delete_message) | [`POST /api/games/{id}/messages/{seq}/delete`](api.md#post-apigamesidmessagesseqdelete) | any key | Delete a message |
| [`edit_direct_message`](#edit_direct_message) | [`POST /api/conversations/{user_id}/messages/{seq}/edit`](api.md#post-apiconversationsuser_idmessagesseqedit) | any key | Edit a direct message |
| [`edit_message`](#edit_message) | [`POST /api/games/{id}/messages/{seq}/edit`](api.md#post-apigamesidmessagesseqedit) | any key | Edit a message |
| [`end_game`](#end_game) | [`POST /api/games/{id}/end`](api.md#post-apigamesidend) | any key | End the game |
| [`files_delete`](#files_delete) | [`POST /api/files/{file_id}/delete`](api.md#post-apifilesfile_iddelete) | any key | Delete a file |
| [`files_delete_bulk`](#files_delete_bulk) | [`POST /api/bulk/files/delete`](api.md#post-apibulkfilesdelete) | any key | Delete a file, for many at once |
| [`files_download_url`](#files_download_url) | [`GET /api/files/{file_id}/download`](api.md#get-apifilesfile_iddownload) | any key | Where to download a file |
| [`files_finish_upload`](#files_finish_upload) | [`POST /api/files/{file_id}/finish`](api.md#post-apifilesfile_idfinish) | any key | Finish an upload |
| [`files_get`](#files_get) | [`GET /api/files/{file_id}`](api.md#get-apifilesfile_id) | any key | One of your files |
| [`files_list`](#files_list) | [`GET /api/files`](api.md#get-apifiles) | any key | List your files |
| [`files_rename`](#files_rename) | [`POST /api/files/{file_id}/rename`](api.md#post-apifilesfile_idrename) | any key | Rename a file |
| [`files_restore`](#files_restore) | [`POST /api/files/{file_id}/restore`](api.md#post-apifilesfile_idrestore) | any key | Restore a deleted file |
| [`files_restore_bulk`](#files_restore_bulk) | [`POST /api/bulk/files/restore`](api.md#post-apibulkfilesrestore) | any key | Restore a deleted file, for many at once |
| [`files_start_upload`](#files_start_upload) | [`POST /api/files`](api.md#post-apifiles) | any key | Start uploading a file |
| [`game_go_back`](#game_go_back) | [`POST /api/games/{id}/back`](api.md#post-apigamesidback) | any key | Go back to a move |
| [`game_move`](#game_move) | [`POST /api/games/{id}/move`](api.md#post-apigamesidmove) | any key | Make a move |
| [`game_redo`](#game_redo) | [`POST /api/games/{id}/redo`](api.md#post-apigamesidredo) | any key | Redo a move |
| [`game_undo`](#game_undo) | [`POST /api/games/{id}/undo`](api.md#post-apigamesidundo) | any key | Undo a move |
| [`get_agent_instructions`](#get_agent_instructions) | [`GET /api/voice/agent`](api.md#get-apivoiceagent) | any key | Get the agent instructions |
| [`get_board`](#get_board) | [`GET /api/board`](api.md#get-apiboard) | any key | See a park's spaces |
| [`get_conversation`](#get_conversation) | [`GET /api/conversations/{user_id}`](api.md#get-apiconversationsuser_id) | any key | Read a conversation |
| [`get_day_summary`](#get_day_summary) | [`GET /api/voice/day`](api.md#get-apivoiceday) | any key | See today's answers |
| [`get_game`](#get_game) | [`GET /api/games/{id}`](api.md#get-apigamesid) | any key | See a table |
| [`get_game_history`](#get_game_history) | [`GET /api/games/{id}/history`](api.md#get-apigamesidhistory) | any key | List a game's moves |
| [`get_game_version`](#get_game_version) | [`GET /api/games/{id}/history/{version}`](api.md#get-apigamesidhistoryversion) | any key | See an earlier board |
| [`get_questions`](#get_questions) | [`GET /api/games/{id}/questions`](api.md#get-apigamesidquestions) | any key | Get the yes or no questions |
| [`get_starter_instructions`](#get_starter_instructions) | [`GET /api/voice/starter`](api.md#get-apivoicestarter) | any key | Get the starter instructions |
| [`get_voice_settings`](#get_voice_settings) | [`GET /api/voice`](api.md#get-apivoice) | any key | See your yes or no settings |
| [`join_game`](#join_game) | [`POST /api/games/{id}/join`](api.md#post-apigamesidjoin) | any key | Join a table |
| [`label_my_session`](#label_my_session) | [`POST /api/account/sessions/{session_id}/label`](api.md#post-apiaccountsessionssession_idlabel) | any key | Name one of your devices |
| [`leave_game`](#leave_game) | [`POST /api/games/{id}/leave`](api.md#post-apigamesidleave) | any key | Leave a table |
| [`list_boards`](#list_boards) | [`GET /api/boards`](api.md#get-apiboards) | any key | List the parks |
| [`list_conversations`](#list_conversations) | [`GET /api/conversations`](api.md#get-apiconversations) | any key | List your conversations |
| [`list_games`](#list_games) | [`GET /api/games`](api.md#get-apigames) | any key | List the tables |
| [`list_messages`](#list_messages) | [`GET /api/games/{id}/messages`](api.md#get-apigamesidmessages) | any key | Read a table's chat |
| [`list_my_sessions`](#list_my_sessions) | [`GET /api/account/sessions`](api.md#get-apiaccountsessions) | any key | Your signed-in devices |
| [`list_people`](#list_people) | [`GET /api/people`](api.md#get-apipeople) | any key | List the people here |
| [`list_team`](#list_team) | [`GET /api/team`](api.md#get-apiteam) | any key | List team |
| [`mark_conversation_read`](#mark_conversation_read) | [`POST /api/conversations/{user_id}/read`](api.md#post-apiconversationsuser_idread) | any key | Mark a conversation read |
| [`mint_api_key`](#mint_api_key) | [`POST /api/keys/self/mint`](api.md#post-apikeysselfmint) | any key | Make a short-lived key for an agent |
| [`my_storage`](#my_storage) | [`GET /api/account/storage`](api.md#get-apiaccountstorage) | any key | Your storage |
| [`pause_game`](#pause_game) | [`POST /api/games/{id}/pause`](api.md#post-apigamesidpause) | any key | Pause the game |
| [`play_again`](#play_again) | [`POST /api/games/{id}/again`](api.md#post-apigamesidagain) | any key | Play again |
| [`remove_bot`](#remove_bot) | [`POST /api/games/{id}/bots/remove`](api.md#post-apigamesidbotsremove) | any key | Remove a computer player |
| [`remove_player`](#remove_player) | [`POST /api/games/{id}/players/remove`](api.md#post-apigamesidplayersremove) | any key | Remove a player |
| [`rename_account`](#rename_account) | [`POST /api/account/rename`](api.md#post-apiaccountrename) | any key | Rename your account |
| [`rename_game`](#rename_game) | [`POST /api/games/{id}/rename`](api.md#post-apigamesidrename) | any key | Rename a table |
| [`request_seat`](#request_seat) | [`POST /api/games/{id}/seat-request`](api.md#post-apigamesidseat-request) | any key | Ask for a computer player's seat |
| [`reset_my_settings`](#reset_my_settings) | [`POST /api/voice/agents/reset`](api.md#post-apivoiceagentsreset) | any key | Reset an agent's own settings |
| [`restart_game`](#restart_game) | [`POST /api/games/{id}/restart`](api.md#post-apigamesidrestart) | any key | Restart the game |
| [`restore_game`](#restore_game) | [`POST /api/games/{id}/restore`](api.md#post-apigamesidrestore) | any key | Restore a table |
| [`resume_game`](#resume_game) | [`POST /api/games/{id}/resume`](api.md#post-apigamesidresume) | any key | Resume the game |
| [`revoke_my_other_sessions`](#revoke_my_other_sessions) | [`POST /api/account/sessions/revoke-others`](api.md#post-apiaccountsessionsrevoke-others) | any key | Sign out all your devices |
| [`revoke_my_session`](#revoke_my_session) | [`POST /api/account/sessions/{session_id}/revoke`](api.md#post-apiaccountsessionssession_idrevoke) | any key | Sign out one of your devices |
| [`revoke_my_session_bulk`](#revoke_my_session_bulk) | [`POST /api/bulk/account/sessions/revoke`](api.md#post-apibulkaccountsessionsrevoke) | any key | Sign out one of your devices, for many at once |
| [`save_notes`](#save_notes) | [`POST /api/voice/notes`](api.md#post-apivoicenotes) | any key | Save notes about the player |
| [`send_direct_message`](#send_direct_message) | [`POST /api/conversations/{user_id}/messages`](api.md#post-apiconversationsuser_idmessages) | any key | Send a direct message |
| [`send_message`](#send_message) | [`POST /api/games/{id}/messages`](api.md#post-apigamesidmessages) | any key | Say something |
| [`set_autoplay`](#set_autoplay) | [`POST /api/games/{id}/autoplay`](api.md#post-apigamesidautoplay) | any key | Turn autoplay on or off |
| [`set_avatar`](#set_avatar) | [`POST /api/account/avatar`](api.md#post-apiaccountavatar) | any key | Set your avatar |
| [`set_character`](#set_character) | [`POST /api/games/{id}/character`](api.md#post-apigamesidcharacter) | any key | Choose your character |
| [`set_game_options`](#set_game_options) | [`POST /api/games/{id}/options`](api.md#post-apigamesidoptions) | any key | Change a table's options |
| [`set_play_settings`](#set_play_settings) | [`POST /api/account/play`](api.md#post-apiaccountplay) | any key | Change your board settings |
| [`set_seat_bot`](#set_seat_bot) | [`POST /api/games/{id}/seat-bot`](api.md#post-apigamesidseat-bot) | any key | Hand a seat to the computer |
| [`set_shortcuts`](#set_shortcuts) | [`POST /api/account/shortcuts`](api.md#post-apiaccountshortcuts) | any key | Change your keyboard shortcuts |
| [`set_silence_plan`](#set_silence_plan) | [`POST /api/voice/silence`](api.md#post-apivoicesilence) | any key | Change what happens in a silence |
| [`set_theme`](#set_theme) | [`POST /api/account/theme`](api.md#post-apiaccounttheme) | any key | Pick your theme |
| [`set_themes`](#set_themes) | [`POST /api/account/themes`](api.md#post-apiaccountthemes) | any key | Replace your own themes |
| [`set_voice_mode`](#set_voice_mode) | [`POST /api/voice/mode`](api.md#post-apivoicemode) | any key | Change how it asks right now |
| [`set_voice_pace`](#set_voice_pace) | [`POST /api/voice/pace`](api.md#post-apivoicepace) | any key | Change the pace |
| [`set_voice_settings`](#set_voice_settings) | [`POST /api/voice`](api.md#post-apivoice) | any key | Change your yes or no settings |
| [`set_voice_style`](#set_voice_style) | [`POST /api/voice/style`](api.md#post-apivoicestyle) | any key | Change how the game speaks |
| [`start_game`](#start_game) | [`POST /api/games/{id}/start`](api.md#post-apigamesidstart) | any key | Start the game |
| [`start_play`](#start_play) | [`GET /api/voice/start`](api.md#get-apivoicestart) | any key | Start playing |
| [`take_late_answer`](#take_late_answer) | [`POST /api/games/{id}/late-answer`](api.md#post-apigamesidlate-answer) | any key | Take a late answer |
| [`wait_for_answer`](#wait_for_answer) | [`POST /api/games/{id}/wait`](api.md#post-apigamesidwait) | any key | Wait for an answer |
| [`whoami`](#whoami) | [`GET /api/whoami`](api.md#get-apiwhoami) | any key | Who am I, in short |

## add_bot

Seat a computer player before the game starts. Only the host may.

|  |  |
|---|---|
| Route | [`POST /api/games/{id}/bots/add`](api.md#post-apigamesidbotsadd) |
| Read only | no |
| Destructive | no |

**Arguments**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `id` | string | yes | at least 1 characters |  |
| `level` | string | no | one of `easy`, `normal`, `hard`; default `normal` | How well it plays. The levels differ only in where a free stall goes, so the edge is small. |

## admin_cancel_login_link

Void an account's live login link without making a new one: a link that went somewhere it should not have. Devices it already signed in stay signed in; admin_revoke_access ends those too. Answers with removed: 0 or 1.

|  |  |
|---|---|
| Route | [`POST /api/admin/users/{user_id}/cancel-login-link`](api.md#post-apiadminusersuser_idcancel-login-link) |
| Read only | no |
| Destructive | yes |

**Arguments**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `user_id` | integer | yes | at least 1 | The account's id, from GET /api/admin/users (admin_list_users over MCP). |

## admin_cancel_login_link_bulk

Runs admin_cancel_login_link once per item: items holds each call's arguments, shared the arguments they have in common (an item's own win). In order; one failing does not stop the rest, and the reply says how each went. At most 100 items.

|  |  |
|---|---|
| Route | [`POST /api/bulk/admin/users/cancel-login-link`](api.md#post-apibulkadminuserscancel-login-link) |
| Read only | no |
| Destructive | yes |

**Arguments**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `items` | array of object | yes |  | One entry per thing to change: its id, and any field that differs from shared. |
| `items[].user_id` | integer | yes | at least 1 | The account's id, from GET /api/admin/users (admin_list_users over MCP). |
| `shared` | object | no |  | Fields every item gets, unless the item sets its own. |

## admin_copy_user_data

Copies what from_user_id made in the app (its themes and shortcuts, its files, and the app's own records) to user_id, as new records, in one step: all of it or none. Sessions, API keys, login and invite links, webhooks, the password, the PIN and two-factor are never copied. Themes and shortcuts are copied only to an account with none of its own. 409 when either account is the owner, an owner seat or a service account; the owner rule applies to both accounts. dry_run says what would be copied and writes nothing.

|  |  |
|---|---|
| Route | [`POST /api/admin/users/{user_id}/copy-from`](api.md#post-apiadminusersuser_idcopy-from) |
| Read only | no |
| Destructive | no |

**Arguments**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `dry_run` | boolean | no |  | Say what would be copied, and write nothing. |
| `from_user_id` | integer | yes | at least 1 | The account whose data is copied. user_id, in the path, receives the copy. |
| `on_name_clash` | string | no | one of `suffix`, `merge`, `skip` | A record whose name the target already has: suffix (the default) copies it with " (from <source's name>)" added; merge puts its items into the target's record of that name where the part supports it, and is suffix elsewhere; skip leaves it out. |
| `user_id` | integer | yes | at least 1 | The account's id, from GET /api/admin/users (admin_list_users over MCP). |

## admin_create_invite_link

One link for a group: each person who opens it joins as a new account with role (user, the default, or viewer), up to max_uses people, for days days. Answers with join_url (shown only now) and the link's details. Revoking or deleting this API key switches the link off.

|  |  |
|---|---|
| Route | [`POST /api/admin/invite-links`](api.md#post-apiadmininvite-links) |
| Read only | no |
| Destructive | no |

**Arguments**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `days` | integer | yes | 1 to 365 |  |
| `label` | string | yes | 1 to 80 characters |  |
| `max_uses` | integer | yes | 1 to 1000 |  |
| `role` | string | no | one of `user`, `viewer`; default `user` | The role each person who joins gets: user, or viewer (reads only). |

## admin_create_mirror

Copies what from_user_id makes in the app to to_user_id, and keeps the copies current: new records, changes and deletes follow within about a minute. two_way mirrors to_user_id's back as well; when a record changed on both sides, the later change wins. Records that arrived through a mirror are never mirrored onward. The parts are copy-from's (themes and shortcuts are not mirrored); the refusals are copy-from's, plus 409 when the two accounts already have a mirror. The first sync runs now, and the reply carries its report. With settings it mirrors the two accounts' settings and no records; two accounts may have one mirror of each kind.

|  |  |
|---|---|
| Route | [`POST /api/admin/mirrors`](api.md#post-apiadminmirrors) |
| Read only | no |
| Destructive | no |

**Arguments**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `from_user_id` | integer | yes | at least 1 | The account whose data is mirrored. |
| `on_name_clash` | string | no | one of `suffix`, `merge`, `skip` | A record whose name the other account already has: suffix (the default) copies it with " (from <name>)" added; skip leaves it out. merge is suffix here. |
| `settings` | boolean | no |  | Mirror the settings instead of the records: the board, keyboard shortcuts, themes, notes for agents, yes or no play and live calls. to_user_id's own are replaced now, and each later change follows as it is saved. |
| `to_user_id` | integer | yes | at least 1 | The account that receives the copies. |
| `two_way` | boolean | no |  | Mirror to_user_id's data back to from_user_id too. When a record changed on both sides, the later change wins. |

## admin_create_user

Make a new account and its first login link, to hand to the person. role is admin, user or viewer (reads only). account_expires_at, when given, is when the account stops working. Answers with user_id and the link. Answers with login_url (open it to sign in; it works once unless max_uses says otherwise), expires_at and max_uses. Any older link the account could still use stops working; its signed-in devices stay signed in. Revoking or deleting this API key voids the link while it is unused, and signs out every device it signed in.

|  |  |
|---|---|
| Route | [`POST /api/admin/users`](api.md#post-apiadminusers) |
| Read only | no |
| Destructive | no |

**Arguments**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `account_expires_at` | string (date-time) or null | no |  | When the account stops working (RFC 3339). Left out: never. expires_in_minutes is the login link's expiry, not this. |
| `display_name` | string | yes | 1 to 80 characters |  |
| `expires_in_minutes` | integer or null | no | 0 to 525600 | 0 never expires. Default auth.login_token_ttl_seconds for a link that works once, auth.multi_use_login_token_ttl_seconds otherwise. |
| `kind` | string | no | one of `person`, `service`; default `person` | person, the default. service is refused (403 service_account): a service account is made by Connect on the owner's API keys screen. |
| `max_uses` | integer or null | no | 0 to 1000 | Sign-ins the link allows: 1-1000, or 0 for unlimited. Default 1. |
| `role` | string | yes | one of `admin`, `user`, `viewer` |  |

## admin_create_view_link

A link that shows the account to whoever opens it, read-only, with no sign-in: what the person sees, minus their sign-in settings. It lasts 7 days and any number of visits unless you say otherwise. The owner rule applies; an owner seat and a service account have none. The path is shown only now.

|  |  |
|---|---|
| Route | [`POST /api/admin/users/{user_id}/view-links`](api.md#post-apiadminusersuser_idview-links) |
| Read only | no |
| Destructive | no |

**Arguments**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `auto_open` | boolean | no |  | Open the view as soon as the link is visited, without the visitor pressing Open view. Needs max_uses 0 (unlimited). Default false. |
| `expires_in_minutes` | integer or null | no | 0 to 525600 | 0 never expires. Default 10080 (7 days). |
| `label` | string | no | at most 80 characters | What the link is for, shown in the list of links. At most 80 characters. |
| `max_uses` | integer or null | no | 0 to 1000 | Visits the link allows: 1-1000, or 0 (the default) for unlimited. |
| `show_banner` | boolean | no |  | Show the visitor a banner saying whose account this is, read-only, with a Stop viewing button. Default false: the view is read-only either way, with nothing saying so. |
| `user_id` | integer | yes | at least 1 | The account's id, from GET /api/admin/users (admin_list_users over MCP). |

## admin_delete_invite_link

Take an invite link off the list and stop it working. The accounts it made stay. admin_restore_invite_link undoes it for a few minutes.

|  |  |
|---|---|
| Route | [`POST /api/admin/invite-links/{link_id}/delete`](api.md#post-apiadmininvite-linkslink_iddelete) |
| Read only | no |
| Destructive | yes |

**Arguments**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `link_id` | string | yes |  | The link's id, from GET /api/admin/invite-links (admin_list_invite_links over MCP). |

## admin_delete_invite_link_bulk

Runs admin_delete_invite_link once per item: items holds each call's arguments, shared the arguments they have in common (an item's own win). In order; one failing does not stop the rest, and the reply says how each went. At most 100 items.

|  |  |
|---|---|
| Route | [`POST /api/bulk/admin/invite-links/delete`](api.md#post-apibulkadmininvite-linksdelete) |
| Read only | no |
| Destructive | yes |

**Arguments**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `items` | array of object | yes |  | One entry per thing to change: its id, and any field that differs from shared. |
| `items[].link_id` | string | yes |  | The link's id, from GET /api/admin/invite-links (admin_list_invite_links over MCP). |
| `shared` | object | no |  | Fields every item gets, unless the item sets its own. |

## admin_delete_mirror

The mirror stops. Its copies stay, as ordinary records of the account they are in, unless remove_copies is true.

|  |  |
|---|---|
| Route | [`POST /api/admin/mirrors/{mirror_id}/delete`](api.md#post-apiadminmirrorsmirror_iddelete) |
| Read only | no |
| Destructive | yes |

**Arguments**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `mirror_id` | integer | yes | at least 1 | The mirror's id, from GET /api/admin/mirrors (admin_list_mirrors over MCP). |
| `remove_copies` | boolean | no |  | Delete the copies the mirror made too. Without it they stay, as ordinary records of the account they are in. |

## admin_delete_user

Remove an account for good, with its sessions, login link and API keys. Cannot be undone: admin_set_user_disabled is the reversible version. Only the owner deletes an admin; nobody deletes the owner or themselves.

|  |  |
|---|---|
| Route | [`POST /api/admin/users/{user_id}/delete`](api.md#post-apiadminusersuser_iddelete) |
| Read only | no |
| Destructive | yes |

**Arguments**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `moved` | boolean | no |  | true once the account moved to another instance and the import there answered: each kind of record then removes here what the move took along (AUTH-89). |
| `user_id` | integer | yes | at least 1 | The account's id, from GET /api/admin/users (admin_list_users over MCP). |

## admin_delete_user_bulk

Runs admin_delete_user once per item: items holds each call's arguments, shared the arguments they have in common (an item's own win). In order; one failing does not stop the rest, and the reply says how each went. At most 100 items.

|  |  |
|---|---|
| Route | [`POST /api/bulk/admin/users/delete`](api.md#post-apibulkadminusersdelete) |
| Read only | no |
| Destructive | yes |

**Arguments**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `items` | array of object | yes |  | One entry per thing to change: its id, and any field that differs from shared. |
| `items[].moved` | boolean | no |  | true once the account moved to another instance and the import there answered: each kind of record then removes here what the move took along (AUTH-89). |
| `items[].user_id` | integer | yes | at least 1 | The account's id, from GET /api/admin/users (admin_list_users over MCP). |
| `shared` | object | no |  | Fields every item gets, unless the item sets its own. |
| `shared.moved` | boolean | no |  | true once the account moved to another instance and the import there answered: each kind of record then removes here what the move took along (AUTH-89). |

## admin_get_theme_defaults

The theme list everyone without their own list sees. themes is null while the built-in ones apply.

|  |  |
|---|---|
| Route | [`GET /api/admin/theme-defaults`](api.md#get-apiadmintheme-defaults) |
| Read only | yes |
| Destructive | no |

**Arguments**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|

## admin_list_files

Every account's files, a page at a time, with whose each one is (user_id, user_name). next is the offset of the following page, or null on the last one.

|  |  |
|---|---|
| Route | [`GET /api/admin/files`](api.md#get-apiadminfiles) |
| Read only | yes |
| Destructive | no |

**Arguments**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `dir` | string | no | one of `asc`, `desc` | Default asc. |
| `limit` | integer | no | 1 to 1000; default `200` | Rows to return. Default 200. |
| `offset` | integer | no | at least 0 | Rows to skip: the next value of the previous page. |
| `q` | string | no |  | Keep files whose name or owner contains this, in any case. |
| `sort` | string | no | one of `name`, `user_name`, `size`, `created_at` | Field to sort the whole list by. Rows without it go last. |

## admin_list_invite_links

Group invite links, a page at a time: label, places used and left, expiry, and whether each still works. The links themselves are never shown again after creation. next is the offset of the following page, or null on the last one.

|  |  |
|---|---|
| Route | [`GET /api/admin/invite-links`](api.md#get-apiadmininvite-links) |
| Read only | yes |
| Destructive | no |

**Arguments**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `dir` | string | no | one of `asc`, `desc` | Default asc. |
| `limit` | integer | no | 1 to 1000; default `200` | Rows to return. Default 200. |
| `offset` | integer | no | at least 0 | Rows to skip: the next value of the previous page. |
| `q` | string | no |  | Keep links whose label or maker contains this, in any case. |
| `sort` | string | no | one of `label`, `used`, `expires_at` | Field to sort the whole list by. Rows without it go last. |

## admin_list_mirrors

Every mirror, or with user_id only those that account is on, with each one's last sync, its report and any error.

|  |  |
|---|---|
| Route | [`GET /api/admin/mirrors`](api.md#get-apiadminmirrors) |
| Read only | yes |
| Destructive | no |

**Arguments**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `user_id` | integer | no | at least 0 | Only the mirrors this account is on, either side. |

## admin_list_user_sessions

Where an account is signed in: every session, with when it started and was last seen. Addresses are shown to the owner and service accounts only. Nobody sees the owner's, and only the owner sees another admin's.

|  |  |
|---|---|
| Route | [`GET /api/admin/users/{user_id}/sessions`](api.md#get-apiadminusersuser_idsessions) |
| Read only | yes |
| Destructive | no |

**Arguments**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `limit` | integer | no | 1 to 1000; default `200` | Rows to return. Default 200. |
| `offset` | integer | no | at least 0 | Rows to skip: the next value of the previous page. |
| `user_id` | integer | yes | at least 1 | The account's id, from GET /api/admin/users (admin_list_users over MCP). |

## admin_list_users

Accounts, a page at a time, including disabled ones, with each one's role and which is the owner. next is the offset of the following page, or null on the last one.

|  |  |
|---|---|
| Route | [`GET /api/admin/users`](api.md#get-apiadminusers) |
| Read only | yes |
| Destructive | no |

**Arguments**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `dir` | string | no | one of `asc`, `desc` | Default asc. |
| `limit` | integer | no | 1 to 1000; default `200` | Rows to return. Default 200. |
| `offset` | integer | no | at least 0 | Rows to skip: the next value of the previous page. |
| `q` | string | no |  | Keep accounts whose name or username contains this, in any case. |
| `sort` | string | no | one of `display_name`, `role`, `disabled`, `created_at` | Field to sort the whole list by. Rows without it go last. |

## admin_list_view_links

The account's view links, newest first, with what each allows and whether it still opens the account. Revoked and expired ones stay listed for 30 days.

|  |  |
|---|---|
| Route | [`GET /api/admin/users/{user_id}/view-links`](api.md#get-apiadminusersuser_idview-links) |
| Read only | yes |
| Destructive | no |

**Arguments**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `user_id` | integer | yes | at least 1 | The account's id, from GET /api/admin/users (admin_list_users over MCP). |

## admin_reissue_login

For someone who lost their device or their link: a fresh login link for their account. Answers with login_url (open it to sign in; it works once unless max_uses says otherwise), expires_at and max_uses. Any older link the account could still use stops working; its signed-in devices stay signed in. Revoking or deleting this API key voids the link while it is unused, and signs out every device it signed in.

|  |  |
|---|---|
| Route | [`POST /api/admin/users/{user_id}/reissue-login`](api.md#post-apiadminusersuser_idreissue-login) |
| Read only | no |
| Destructive | no |

**Arguments**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `expires_in_minutes` | integer or null | no | 0 to 525600 | 0 never expires. Default auth.login_token_ttl_seconds for a link that works once, auth.multi_use_login_token_ttl_seconds otherwise. |
| `max_uses` | integer or null | no | 0 to 1000 | Sign-ins the link allows: 1-1000, or 0 for unlimited. Default 1. |
| `user_id` | integer | yes | at least 1 | The account's id, from GET /api/admin/users (admin_list_users over MCP). |

## admin_rename_invite_link

Change the label people see on an invite link's join page (1-80 characters). expect, when given, is the label you think it has now.

|  |  |
|---|---|
| Route | [`POST /api/admin/invite-links/{link_id}/rename`](api.md#post-apiadmininvite-linkslink_idrename) |
| Read only | no |
| Destructive | no |

**Arguments**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `expect` | string or null | no |  | The label you think it has. Answers 409 if it has another. |
| `label` | string | yes | 1 to 80 characters | 1-80 characters. |
| `link_id` | string | yes |  | The link's id, from GET /api/admin/invite-links (admin_list_invite_links over MCP). |

## admin_rename_user

Change another account's display name (1-80 characters). Only the owner, or an instance admin, renames an admin. expect, when given, is the name you think it has now; if it changed meanwhile the rename is refused with the current name.

|  |  |
|---|---|
| Route | [`POST /api/admin/users/{user_id}/rename`](api.md#post-apiadminusersuser_idrename) |
| Read only | no |
| Destructive | no |

**Arguments**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `display_name` | string | yes | 1 to 80 characters | 1-80 characters. |
| `expect` | string or null | no |  | The name you think they have. Answers 409 if it is another. |
| `user_id` | integer | yes | at least 1 | The account's id, from GET /api/admin/users (admin_list_users over MCP). |

## admin_reset_two_factor

For someone who lost both their phone and their recovery codes: switches their two-factor sign-in off so a login link lets them in again. Only the owner resets an admin's; the owner's is reset from a shell.

|  |  |
|---|---|
| Route | [`POST /api/admin/users/{user_id}/reset-two-factor`](api.md#post-apiadminusersuser_idreset-two-factor) |
| Read only | no |
| Destructive | yes |

**Arguments**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `user_id` | integer | yes | at least 1 | The account's id, from GET /api/admin/users (admin_list_users over MCP). |

## admin_reset_two_factor_bulk

Runs admin_reset_two_factor once per item: items holds each call's arguments, shared the arguments they have in common (an item's own win). In order; one failing does not stop the rest, and the reply says how each went. At most 100 items.

|  |  |
|---|---|
| Route | [`POST /api/bulk/admin/users/reset-two-factor`](api.md#post-apibulkadminusersreset-two-factor) |
| Read only | no |
| Destructive | yes |

**Arguments**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `items` | array of object | yes |  | One entry per thing to change: its id, and any field that differs from shared. |
| `items[].user_id` | integer | yes | at least 1 | The account's id, from GET /api/admin/users (admin_list_users over MCP). |
| `shared` | object | no |  | Fields every item gets, unless the item sets its own. |

## admin_restore_invite_link

Bring back an invite link deleted in the last few minutes, working as before. The link then counts as this key's: revoking the key switches it off.

|  |  |
|---|---|
| Route | [`POST /api/admin/invite-links/{link_id}/restore`](api.md#post-apiadmininvite-linkslink_idrestore) |
| Read only | no |
| Destructive | no |

**Arguments**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `link_id` | string | yes |  | The link's id, from GET /api/admin/invite-links (admin_list_invite_links over MCP). |

## admin_restore_invite_link_bulk

Runs admin_restore_invite_link once per item: items holds each call's arguments, shared the arguments they have in common (an item's own win). In order; one failing does not stop the rest, and the reply says how each went. At most 100 items.

|  |  |
|---|---|
| Route | [`POST /api/bulk/admin/invite-links/restore`](api.md#post-apibulkadmininvite-linksrestore) |
| Read only | no |
| Destructive | no |

**Arguments**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `items` | array of object | yes |  | One entry per thing to change: its id, and any field that differs from shared. |
| `items[].link_id` | string | yes |  | The link's id, from GET /api/admin/invite-links (admin_list_invite_links over MCP). |
| `shared` | object | no |  | Fields every item gets, unless the item sets its own. |

## admin_revoke_access

For an account that may be compromised: ends every session and voids its live login link and every API key it holds, at once. The account stays enabled; admin_reissue_login lets its owner back in. The owner and your own account cannot be revoked.

|  |  |
|---|---|
| Route | [`POST /api/admin/users/{user_id}/revoke-access`](api.md#post-apiadminusersuser_idrevoke-access) |
| Read only | no |
| Destructive | yes |

**Arguments**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `user_id` | integer | yes | at least 1 | The account's id, from GET /api/admin/users (admin_list_users over MCP). |

## admin_revoke_access_bulk

Runs admin_revoke_access once per item: items holds each call's arguments, shared the arguments they have in common (an item's own win). In order; one failing does not stop the rest, and the reply says how each went. At most 100 items.

|  |  |
|---|---|
| Route | [`POST /api/bulk/admin/users/revoke-access`](api.md#post-apibulkadminusersrevoke-access) |
| Read only | no |
| Destructive | yes |

**Arguments**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `items` | array of object | yes |  | One entry per thing to change: its id, and any field that differs from shared. |
| `items[].user_id` | integer | yes | at least 1 | The account's id, from GET /api/admin/users (admin_list_users over MCP). |
| `shared` | object | no |  | Fields every item gets, unless the item sets its own. |

## admin_revoke_invite_link

Stop an invite link from letting anyone else join or sign in through it. Accounts it already made keep working. Cannot be switched back on.

|  |  |
|---|---|
| Route | [`POST /api/admin/invite-links/{link_id}/revoke`](api.md#post-apiadmininvite-linkslink_idrevoke) |
| Read only | no |
| Destructive | yes |

**Arguments**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `link_id` | string | yes |  | The link's id, from GET /api/admin/invite-links (admin_list_invite_links over MCP). |

## admin_revoke_invite_link_bulk

Runs admin_revoke_invite_link once per item: items holds each call's arguments, shared the arguments they have in common (an item's own win). In order; one failing does not stop the rest, and the reply says how each went. At most 100 items.

|  |  |
|---|---|
| Route | [`POST /api/bulk/admin/invite-links/revoke`](api.md#post-apibulkadmininvite-linksrevoke) |
| Read only | no |
| Destructive | yes |

**Arguments**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `items` | array of object | yes |  | One entry per thing to change: its id, and any field that differs from shared. |
| `items[].link_id` | string | yes |  | The link's id, from GET /api/admin/invite-links (admin_list_invite_links over MCP). |
| `shared` | object | no |  | Fields every item gets, unless the item sets its own. |

## admin_revoke_user_session

End one of an account's sessions, rather than all of them with admin_revoke_access.

|  |  |
|---|---|
| Route | [`POST /api/admin/users/{user_id}/sessions/{session_id}/revoke`](api.md#post-apiadminusersuser_idsessionssession_idrevoke) |
| Read only | no |
| Destructive | yes |

**Arguments**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `session_id` | string | yes |  | The device's id, from GET /api/account/sessions or GET /api/admin/users/{user_id}/sessions (list_my_sessions or admin_list_user_sessions over MCP). |
| `user_id` | integer | yes | at least 1 | The account's id, from GET /api/admin/users (admin_list_users over MCP). |

## admin_revoke_user_session_bulk

Runs admin_revoke_user_session once per item: items holds each call's arguments, shared the arguments they have in common (an item's own win). In order; one failing does not stop the rest, and the reply says how each went. At most 100 items.

|  |  |
|---|---|
| Route | [`POST /api/bulk/admin/users/sessions/revoke`](api.md#post-apibulkadminuserssessionsrevoke) |
| Read only | no |
| Destructive | yes |

**Arguments**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `items` | array of object | yes |  | One entry per thing to change: its id, and any field that differs from shared. |
| `items[].session_id` | string | yes |  | The device's id, from GET /api/account/sessions or GET /api/admin/users/{user_id}/sessions (list_my_sessions or admin_list_user_sessions over MCP). |
| `items[].user_id` | integer | yes | at least 1 | The account's id, from GET /api/admin/users (admin_list_users over MCP). |
| `shared` | object | no |  | Fields every item gets, unless the item sets its own. |

## admin_revoke_view_link

The link stops working, and every view it has open ends. The owner rule applies.

|  |  |
|---|---|
| Route | [`POST /api/admin/users/{user_id}/view-links/{link_id}/revoke`](api.md#post-apiadminusersuser_idview-linkslink_idrevoke) |
| Read only | no |
| Destructive | yes |

**Arguments**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `link_id` | string | yes | 1 to 64 characters | The link's id, from the list of the account's view links. |
| `user_id` | integer | yes | at least 1 | The account's id, from GET /api/admin/users (admin_list_users over MCP). |

## admin_set_invite_link_limits

Set how many people the link may take in (never fewer than have joined) and, when days is given, a new expiry counted from now. The link then counts as this key's: revoking the key switches it off.

|  |  |
|---|---|
| Route | [`POST /api/admin/invite-links/{link_id}/limits`](api.md#post-apiadmininvite-linkslink_idlimits) |
| Read only | no |
| Destructive | no |

**Arguments**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `days` | integer or null | no | 1 to 365 | Counted from now. Leave out to keep the expiry. |
| `link_id` | string | yes |  | The link's id, from GET /api/admin/invite-links (admin_list_invite_links over MCP). |
| `max_uses` | integer | yes | 1 to 1000 | Not fewer than have joined. |

## admin_set_theme_defaults

Replace the theme list everyone without their own list sees, 1 to 40 themes in the Theme schema of the API reference. null puts the built-in themes back.

|  |  |
|---|---|
| Route | [`POST /api/admin/theme-defaults`](api.md#post-apiadmintheme-defaults) |
| Read only | no |
| Destructive | no |

**Arguments**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `builtins` | integer | no |  | Which built-in themes this list has seen: the highest since in Theme.builtIn (static/js/theme.js) when it was saved. Built-in themes added after that join the list the browser shows. Left out: 0, the first ones. |
| `themes` | array of object or null | no |  | 1 to 40 themes. null goes back to the built-in ones. |
| `themes[].accent` | string | yes |  | The main color: what you can press. |
| `themes[].background` | string | no |  | The page. Left out: the mode's own. |
| `themes[].button` | object or null | no |  | How the theme's buttons look. A choice left out is the default (rounded, normal, raised, normal). |
| `themes[].button.case` | string | no | one of `normal`, `upper` |  |
| `themes[].button.depth` | string | no | one of `flat`, `raised`, `glossy` |  |
| `themes[].button.shape` | string | no | one of `square`, `soft`, `rounded`, `pill` |  |
| `themes[].button.weight` | string | no | one of `normal`, `medium`, `bold` |  |
| `themes[].dark` | object or null | no |  | A light theme's colors for dark mode, kept while it is light. Switching the theme to dark swaps them in. A light theme's light (or a dark theme's dark) is dropped. |
| `themes[].dark.accent` | string | yes |  | The main color: what you can press. |
| `themes[].dark.background` | string | no |  | The page. Left out: the mode's own. |
| `themes[].dark.overrides` | map of string | no |  | Worked-out colors replaced by name: text, accent, accentFg, accentText, second, secondFg, secondText, link, navLink, background, surface, nested, chrome, bar (the bar across the top), barText, info, infoBorder, border, rowOdd and rowEven (alternating table rows), and for each button variant V (Secondary, Success, Danger, Warning, Info, Light, Dark) btnV, btnVFg and btnVText. Leaving one out puts the readable color back. |
| `themes[].dark.second` | string | yes |  | Says where you are: active nav item, headings, info. |
| `themes[].dark.surface` | string | no |  | Cards. Left out: the mode's own. |
| `themes[].id` | string | yes |  | Lower-case letters, digits, - and _, up to 32. |
| `themes[].light` | object or null | no |  | A dark theme's colors for light mode, kept while it is dark. Switching the theme to light swaps them in. |
| `themes[].light.accent` | string | yes |  | The main color: what you can press. |
| `themes[].light.background` | string | no |  | The page. Left out: the mode's own. |
| `themes[].light.overrides` | map of string | no |  | Worked-out colors replaced by name: text, accent, accentFg, accentText, second, secondFg, secondText, link, navLink, background, surface, nested, chrome, bar (the bar across the top), barText, info, infoBorder, border, rowOdd and rowEven (alternating table rows), and for each button variant V (Secondary, Success, Danger, Warning, Info, Light, Dark) btnV, btnVFg and btnVText. Leaving one out puts the readable color back. |
| `themes[].light.second` | string | yes |  | Says where you are: active nav item, headings, info. |
| `themes[].light.surface` | string | no |  | Cards. Left out: the mode's own. |
| `themes[].mode` | string | yes | one of `light`, `dark` |  |
| `themes[].name` | string | yes |  | 1 to 60 characters. |
| `themes[].overrides` | map of string | no |  | Worked-out colors replaced by name: text, accent, accentFg, accentText, second, secondFg, secondText, link, navLink, background, surface, nested, chrome, bar (the bar across the top), barText, info, infoBorder, border, rowOdd and rowEven (alternating table rows), and for each button variant V (Secondary, Success, Danger, Warning, Info, Light, Dark) btnV, btnVFg and btnVText. Leaving one out puts the readable color back. |
| `themes[].second` | string | yes |  | Says where you are: active nav item, headings, info. |
| `themes[].surface` | string | no |  | Cards. Left out: the mode's own. |

## admin_set_user_disabled

Switch an account off (disabled: true) or back on (false). Disabling signs it out everywhere and voids its live login link; its API keys stop working while it is off. Reversible. The owner and your own account cannot be disabled.

|  |  |
|---|---|
| Route | [`POST /api/admin/users/{user_id}/disabled`](api.md#post-apiadminusersuser_iddisabled) |
| Read only | no |
| Destructive | no |

**Arguments**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `disabled` | boolean | yes |  |  |
| `user_id` | integer | yes | at least 1 | The account's id, from GET /api/admin/users (admin_list_users over MCP). |

## admin_set_user_disabled_bulk

Runs admin_set_user_disabled once per item: items holds each call's arguments, shared the arguments they have in common (an item's own win). In order; one failing does not stop the rest, and the reply says how each went. At most 100 items.

|  |  |
|---|---|
| Route | [`POST /api/bulk/admin/users/disabled`](api.md#post-apibulkadminusersdisabled) |
| Read only | no |
| Destructive | no |

**Arguments**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `items` | array of object | yes |  | One entry per thing to change: its id, and any field that differs from shared. |
| `items[].disabled` | boolean | no |  |  |
| `items[].user_id` | integer | yes | at least 1 | The account's id, from GET /api/admin/users (admin_list_users over MCP). |
| `shared` | object | no |  | Fields every item gets, unless the item sets its own. |
| `shared.disabled` | boolean | no |  |  |

## admin_set_user_expiry

expires_at is when the account stops working (RFC 3339), or null for never. Once it passes the account counts as disabled: sign-in, its sessions and its keys stop, and housekeeping disables it and revokes its access. A later expiry does not re-enable an account housekeeping already disabled. It must be in the future. The owner's account never expires, nobody sets their own, and only the owner sets an admin's.

|  |  |
|---|---|
| Route | [`POST /api/admin/users/{user_id}/expiry`](api.md#post-apiadminusersuser_idexpiry) |
| Read only | no |
| Destructive | no |

**Arguments**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `expires_at` | string (date-time) or null | yes |  | When the account stops working (RFC 3339), or null for never. |
| `user_id` | integer | yes | at least 1 | The account's id, from GET /api/admin/users (admin_list_users over MCP). |

## admin_set_user_role

Make an account an admin, an ordinary user, or a viewer, who may read but change nothing. Only the owner takes an admin's rights away; the owner is always an admin, and nobody changes their own role. Becoming an admin ends the account's sessions and live login link. Inside an instance, only the owner makes or unmakes an instance_admin, and an instance_admin may take an admin's rights away.

|  |  |
|---|---|
| Route | [`POST /api/admin/users/{user_id}/role`](api.md#post-apiadminusersuser_idrole) |
| Read only | no |
| Destructive | no |

**Arguments**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `role` | string | yes | one of `instance_admin`, `admin`, `user`, `viewer` |  |
| `user_id` | integer | yes | at least 1 | The account's id, from GET /api/admin/users (admin_list_users over MCP). |

## admin_set_user_role_bulk

Runs admin_set_user_role once per item: items holds each call's arguments, shared the arguments they have in common (an item's own win). In order; one failing does not stop the rest, and the reply says how each went. At most 100 items.

|  |  |
|---|---|
| Route | [`POST /api/bulk/admin/users/role`](api.md#post-apibulkadminusersrole) |
| Read only | no |
| Destructive | no |

**Arguments**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `items` | array of object | yes |  | One entry per thing to change: its id, and any field that differs from shared. |
| `items[].role` | string | no | one of `instance_admin`, `admin`, `user`, `viewer` |  |
| `items[].user_id` | integer | yes | at least 1 | The account's id, from GET /api/admin/users (admin_list_users over MCP). |
| `shared` | object | no |  | Fields every item gets, unless the item sets its own. |
| `shared.role` | string | no | one of `instance_admin`, `admin`, `user`, `viewer` |  |

## admin_set_user_theme

Put one theme (the Theme schema) on another account and make it the one it uses. It starts from the list the account sees now (its own, else the defaults, else the built-in ones), replaces the theme with the same id or adds it at the end (at most 40), and saves that as the account's own list. Only the owner does this to an admin, and nobody to the owner.

|  |  |
|---|---|
| Route | [`POST /api/admin/users/{user_id}/theme`](api.md#post-apiadminusersuser_idtheme) |
| Read only | no |
| Destructive | no |

**Arguments**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `theme` | object | yes |  | The theme to put on the account and make its pick, in the Theme schema. One with the same id replaces it. |
| `theme.accent` | string | yes |  | The main color: what you can press. |
| `theme.background` | string | no |  | The page. Left out: the mode's own. |
| `theme.button` | object or null | no |  | How the theme's buttons look. A choice left out is the default (rounded, normal, raised, normal). |
| `theme.button.case` | string | no | one of `normal`, `upper` |  |
| `theme.button.depth` | string | no | one of `flat`, `raised`, `glossy` |  |
| `theme.button.shape` | string | no | one of `square`, `soft`, `rounded`, `pill` |  |
| `theme.button.weight` | string | no | one of `normal`, `medium`, `bold` |  |
| `theme.dark` | object or null | no |  | A light theme's colors for dark mode, kept while it is light. Switching the theme to dark swaps them in. A light theme's light (or a dark theme's dark) is dropped. |
| `theme.dark.accent` | string | yes |  | The main color: what you can press. |
| `theme.dark.background` | string | no |  | The page. Left out: the mode's own. |
| `theme.dark.overrides` | map of string | no |  | Worked-out colors replaced by name: text, accent, accentFg, accentText, second, secondFg, secondText, link, navLink, background, surface, nested, chrome, bar (the bar across the top), barText, info, infoBorder, border, rowOdd and rowEven (alternating table rows), and for each button variant V (Secondary, Success, Danger, Warning, Info, Light, Dark) btnV, btnVFg and btnVText. Leaving one out puts the readable color back. |
| `theme.dark.second` | string | yes |  | Says where you are: active nav item, headings, info. |
| `theme.dark.surface` | string | no |  | Cards. Left out: the mode's own. |
| `theme.id` | string | yes |  | Lower-case letters, digits, - and _, up to 32. |
| `theme.light` | object or null | no |  | A dark theme's colors for light mode, kept while it is dark. Switching the theme to light swaps them in. |
| `theme.light.accent` | string | yes |  | The main color: what you can press. |
| `theme.light.background` | string | no |  | The page. Left out: the mode's own. |
| `theme.light.overrides` | map of string | no |  | Worked-out colors replaced by name: text, accent, accentFg, accentText, second, secondFg, secondText, link, navLink, background, surface, nested, chrome, bar (the bar across the top), barText, info, infoBorder, border, rowOdd and rowEven (alternating table rows), and for each button variant V (Secondary, Success, Danger, Warning, Info, Light, Dark) btnV, btnVFg and btnVText. Leaving one out puts the readable color back. |
| `theme.light.second` | string | yes |  | Says where you are: active nav item, headings, info. |
| `theme.light.surface` | string | no |  | Cards. Left out: the mode's own. |
| `theme.mode` | string | yes | one of `light`, `dark` |  |
| `theme.name` | string | yes |  | 1 to 60 characters. |
| `theme.overrides` | map of string | no |  | Worked-out colors replaced by name: text, accent, accentFg, accentText, second, secondFg, secondText, link, navLink, background, surface, nested, chrome, bar (the bar across the top), barText, info, infoBorder, border, rowOdd and rowEven (alternating table rows), and for each button variant V (Secondary, Success, Danger, Warning, Info, Light, Dark) btnV, btnVFg and btnVText. Leaving one out puts the readable color back. |
| `theme.second` | string | yes |  | Says where you are: active nav item, headings, info. |
| `theme.surface` | string | no |  | Cards. Left out: the mode's own. |
| `user_id` | integer | yes | at least 1 | The account's id, from GET /api/admin/users (admin_list_users over MCP). |

## admin_storage

How many bytes everyone's files use together, and this instance's storage limit (0 for none).

|  |  |
|---|---|
| Route | [`GET /api/admin/storage`](api.md#get-apiadminstorage) |
| Read only | yes |
| Destructive | no |

**Arguments**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|

## admin_switch_on_invite_link

Undo admin_revoke_invite_link: anyone still holding the link can use it again. The link then counts as this key's: revoking the key switches it off.

|  |  |
|---|---|
| Route | [`POST /api/admin/invite-links/{link_id}/switch-on`](api.md#post-apiadmininvite-linkslink_idswitch-on) |
| Read only | no |
| Destructive | no |

**Arguments**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `link_id` | string | yes |  | The link's id, from GET /api/admin/invite-links (admin_list_invite_links over MCP). |

## admin_switch_on_invite_link_bulk

Runs admin_switch_on_invite_link once per item: items holds each call's arguments, shared the arguments they have in common (an item's own win). In order; one failing does not stop the rest, and the reply says how each went. At most 100 items.

|  |  |
|---|---|
| Route | [`POST /api/bulk/admin/invite-links/switch-on`](api.md#post-apibulkadmininvite-linksswitch-on) |
| Read only | no |
| Destructive | no |

**Arguments**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `items` | array of object | yes |  | One entry per thing to change: its id, and any field that differs from shared. |
| `items[].link_id` | string | yes |  | The link's id, from GET /api/admin/invite-links (admin_list_invite_links over MCP). |
| `shared` | object | no |  | Fields every item gets, unless the item sets its own. |

## admin_sync_mirror

Runs the mirror's sync now and answers with it; the sync also runs on its own every 30 seconds or so.

|  |  |
|---|---|
| Route | [`POST /api/admin/mirrors/{mirror_id}/sync`](api.md#post-apiadminmirrorsmirror_idsync) |
| Read only | no |
| Destructive | no |

**Arguments**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `mirror_id` | integer | yes | at least 1 | The mirror's id, from GET /api/admin/mirrors (admin_list_mirrors over MCP). |

## answer_question

Send the player's yes or no, or default after silence. The game makes the move. The reply has what the move did, and the next question when one is open already. The reply comes at once: showing has what the move did, with the time until the player sees each part. Tell it in that order, then call get_questions for the next question. An assistant's own yes or no is not the player's answer: send it only when they say what the player answered, by assistant. With tone.roll_no ask_again, a no to rolling changes nothing and the game asks again; with pause, the first asks again after ask_after_ms and the second pauses the game. In mode no_limit default is refused while a question is open. When said is not empty the game chose the move: do not say that the player did.

|  |  |
|---|---|
| Route | [`POST /api/games/{id}/answer`](api.md#post-apigamesidanswer) |
| Read only | no |
| Destructive | no |

**Arguments**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `answer` | string | yes | one of `yes`, `no`, `default` | yes, no, or default for the default move after silence. Silence is not a yes. |
| `by` | string | yes | one of `player`, `assistant`, `game` | Who gave it: player, assistant for one who reports the player's own answer, or game for default. |
| `heard` | string | no | at most 300 characters; default `` | The words you heard, as you heard them, for the player's helpers. Up to 300 characters. |
| `how` | string or null | no | one of `tap`, `words`, `hidden` | For the game's own page: how the answer came. |
| `id` | string | yes | at least 1 characters |  |
| `move` | string | yes |  | The move of the question being answered: the first of questions. |
| `ms` | integer or null | no |  | How long the player took from the end of the question, in milliseconds, when you know it. |
| `prompted` | boolean | no | default `false` | Whether the question before the answer had "say yes" in it. |
| `version` | integer | yes |  | The version get_questions gave. |
| `wait_seconds` | integer or null | no | 0 to 50 | Wait up to this many seconds, 0 to 50, for the next question to open, and answer as soon as one does. Left out, an MCP tool waits 20 and anything else 0. |

## answer_seat_request

Answer someone who asked for a computer player's seat. Only the host or an admin may.

|  |  |
|---|---|
| Route | [`POST /api/games/{id}/seat-request/answer`](api.md#post-apigamesidseat-requestanswer) |
| Read only | no |
| Destructive | no |

**Arguments**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `accept` | boolean | yes |  | true gives them the seat, false turns them down. |
| `id` | string | yes | at least 1 characters |  |
| `user_id` | integer | yes |  | Who asked, from the table's requests. |

## cancel_my_login_link

Void your account's live login link without making a new one. Devices it already signed in stay signed in. Answers with removed: 0 or 1.

|  |  |
|---|---|
| Route | [`POST /api/account/login-link/cancel`](api.md#post-apiaccountlogin-linkcancel) |
| Read only | no |
| Destructive | yes |

**Arguments**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|

## cancel_seat_request

Take back your request for a computer player's seat.

|  |  |
|---|---|
| Route | [`POST /api/games/{id}/seat-request/cancel`](api.md#post-apigamesidseat-requestcancel) |
| Read only | no |
| Destructive | no |

**Arguments**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `id` | string | yes | at least 1 characters | The table's id, from list_games. |

## clear_avatar

Back to your initials.

|  |  |
|---|---|
| Route | [`POST /api/account/avatar/clear`](api.md#post-apiaccountavatarclear) |
| Read only | no |
| Destructive | yes |

**Arguments**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|

## create_game

Open a table and take its first seat. You are its host.

|  |  |
|---|---|
| Route | [`POST /api/games`](api.md#post-apigames) |
| Read only | no |
| Destructive | no |

**Arguments**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `ask_buy` | boolean | no | default `false` | Ask people before a stall is bought. The printed rules buy it at once. |
| `character` | string | no |  | Who you play as: snail, toad, robin, beetle, hedgehog or newt. The first one when left out. |
| `closing` | integer | no | default `100` | The park closes after this many rounds and the richest player wins: 25, 50, 100, or 0 for never. |
| `max_players` | integer | no | 2 to 4; default `4` | Seats at the table, 2 to 4. |
| `name` | string | yes | at most 60 characters | The table's name, 1 to 60 characters. |
| `pace_ms` | integer | no | default `2500` | How long each move stays up before a computer player's next: 800, 1500, 2500, 4000, 6000, 10000, 15000 or 25000 milliseconds. The last three show one thing at a time. |
| `park` | string | no | one of `1990`, `clover`, `default`; default `1990` | The park to play in; list_boards has them. |
| `practice` | boolean | no | default `false` | For trying things out: yes or no answers at this table are not kept, in the day's summary or anywhere. |
| `rules` | string | no | one of `classic`, `standard`; default `classic` | The rules to play by. In classic (1990), shows and the puddle pay into the well, whoever lands there takes what is in it, and not being able to afford a stall ends the game. In standard (2006), that money goes to the bank, the well is a resting place, and a stall you cannot afford is left alone. |

## create_my_login_link

A link that signs your own account in on a browser or another device. An API key may ask only if your account let it, from a browser session (POST /api/keys/{key_id}/sign-in); its link works once, for at most 15 minutes. Only works if this key was allowed to make sign-in links, on the API keys card. Answers with login_url (open it to sign in; it works once, for at most 15 minutes), expires_at and max_uses. Any older link the account could still use stops working; its signed-in devices stay signed in. Revoking or deleting this API key voids the link while it is unused, and signs out every device it signed in.

|  |  |
|---|---|
| Route | [`POST /api/account/login-link`](api.md#post-apiaccountlogin-link) |
| Read only | no |
| Destructive | no |

**Arguments**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `expires_in_minutes` | integer or null | no | 0 to 525600 | 0 never expires. Default auth.login_token_ttl_seconds for a link that works once, auth.multi_use_login_token_ttl_seconds otherwise. |
| `max_uses` | integer or null | no | 0 to 1000 | Sign-ins the link allows: 1-1000, or 0 for unlimited. Default 1. |

## delete_direct_message

Take back a message of your own, for both of you. It cannot be undone.

|  |  |
|---|---|
| Route | [`POST /api/conversations/{user_id}/messages/{seq}/delete`](api.md#post-apiconversationsuser_idmessagesseqdelete) |
| Read only | no |
| Destructive | yes |

**Arguments**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `seq` | integer | yes |  | The message's seq. |
| `user_id` | integer | yes | at least 1 | The other person's id. |

## delete_game

Delete a table with its history and chat. restore_game puts it back within ten minutes. Only the host or an admin may.

|  |  |
|---|---|
| Route | [`POST /api/games/{id}/delete`](api.md#post-apigamesiddelete) |
| Read only | no |
| Destructive | yes |

**Arguments**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `id` | string | yes | at least 1 characters | The table's id, from list_games. |

## delete_message

Take back a message of your own; an admin may take back anyone's. It cannot be undone.

|  |  |
|---|---|
| Route | [`POST /api/games/{id}/messages/{seq}/delete`](api.md#post-apigamesidmessagesseqdelete) |
| Read only | no |
| Destructive | yes |

**Arguments**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `id` | string | yes | at least 1 characters |  |
| `seq` | integer | yes |  | The message's seq. |

## edit_direct_message

Change a message of your own.

|  |  |
|---|---|
| Route | [`POST /api/conversations/{user_id}/messages/{seq}/edit`](api.md#post-apiconversationsuser_idmessagesseqedit) |
| Read only | no |
| Destructive | no |

**Arguments**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `seq` | integer | yes |  | The message's seq. |
| `text` | string | yes | at most 2000 characters | 1 to 2000 characters. |
| `user_id` | integer | yes | at least 1 | The other person's id. |

## edit_message

Change a message of your own.

|  |  |
|---|---|
| Route | [`POST /api/games/{id}/messages/{seq}/edit`](api.md#post-apigamesidmessagesseqedit) |
| Read only | no |
| Destructive | no |

**Arguments**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `id` | string | yes | at least 1 characters |  |
| `seq` | integer | yes |  | The message's seq. |
| `text` | string | yes | at most 500 characters | 1 to 500 characters. |

## end_game

Stop a game with no winner. It stays, to be looked at. Only the host or an admin may.

|  |  |
|---|---|
| Route | [`POST /api/games/{id}/end`](api.md#post-apigamesidend) |
| Read only | no |
| Destructive | yes |

**Arguments**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `id` | string | yes | at least 1 characters | The table's id, from list_games. |

## files_delete

Move one of your files to the bin. It can be restored for ten minutes; after that it is gone. files_restore brings it back.

|  |  |
|---|---|
| Route | [`POST /api/files/{file_id}/delete`](api.md#post-apifilesfile_iddelete) |
| Read only | no |
| Destructive | yes |

**Arguments**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `file_id` | string | yes |  | The file's id, from GET /api/files (files_list over MCP). |

## files_delete_bulk

Runs files_delete once per item: items holds each call's arguments, shared the arguments they have in common (an item's own win). In order; one failing does not stop the rest, and the reply says how each went. At most 100 items.

|  |  |
|---|---|
| Route | [`POST /api/bulk/files/delete`](api.md#post-apibulkfilesdelete) |
| Read only | no |
| Destructive | yes |

**Arguments**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `items` | array of object | yes |  | One entry per thing to change: its id, and any field that differs from shared. |
| `items[].file_id` | string | yes |  | The file's id, from GET /api/files (files_list over MCP). |
| `shared` | object | no |  | Fields every item gets, unless the item sets its own. |

## files_download_url

The address of one of your files. GET it over HTTP with the same Authorization: Bearer header this MCP connection uses; the bytes do not come through MCP.

|  |  |
|---|---|
| Route | [`GET /api/files/{file_id}/download`](api.md#get-apifilesfile_iddownload) |
| Read only | yes |
| Destructive | no |

**Arguments**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `file_id` | string | yes |  | The file's id, from GET /api/files (files_list over MCP). |

## files_finish_upload

Seal an upload once every piece has arrived; the file is then ready to download. Asked again, it answers the same. If pieces are missing it says how many arrived (received).

|  |  |
|---|---|
| Route | [`POST /api/files/{file_id}/finish`](api.md#post-apifilesfile_idfinish) |
| Read only | no |
| Destructive | no |

**Arguments**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `file_id` | string | yes |  | The file's id, from GET /api/files (files_list over MCP). |

## files_get

One file: its details, and for an unfinished upload how many pieces have arrived (received), which is where to resume.

|  |  |
|---|---|
| Route | [`GET /api/files/{file_id}`](api.md#get-apifilesfile_id) |
| Read only | yes |
| Destructive | no |

**Arguments**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `file_id` | string | yes |  | The file's id, from GET /api/files (files_list over MCP). |

## files_list

Your uploaded files, a page at a time: id, name, type, size, state (always ready: a file still uploading is not listed) and when. next is the offset of the following page, or null on the last one.

|  |  |
|---|---|
| Route | [`GET /api/files`](api.md#get-apifiles) |
| Read only | yes |
| Destructive | no |

**Arguments**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `dir` | string | no | one of `asc`, `desc` | Default asc. |
| `limit` | integer | no | 1 to 1000; default `200` | Rows to return. Default 200. |
| `offset` | integer | no | at least 0 | Rows to skip: the next value of the previous page. |
| `q` | string | no |  | Keep files whose name contains this, in any case. |
| `sort` | string | no | one of `name`, `size`, `created_at` | Field to sort the whole list by. Rows without it go last. |

## files_rename

Give one of your files a new name. expect, when given, is the name you think it has now; a rename made meanwhile is refused with the current name.

|  |  |
|---|---|
| Route | [`POST /api/files/{file_id}/rename`](api.md#post-apifilesfile_idrename) |
| Read only | no |
| Destructive | no |

**Arguments**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `expect` | string or null | no |  | The name you think it has. Answers 409 if it has another. |
| `file_id` | string | yes |  | The file's id, from GET /api/files (files_list over MCP). |
| `name` | string | yes |  | Cleaned like an upload's name. 1-255 bytes. |

## files_restore

Bring back a file you deleted, while it is still in the bin and your storage quota has room.

|  |  |
|---|---|
| Route | [`POST /api/files/{file_id}/restore`](api.md#post-apifilesfile_idrestore) |
| Read only | no |
| Destructive | no |

**Arguments**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `file_id` | string | yes |  | The file's id, from GET /api/files (files_list over MCP). |

## files_restore_bulk

Runs files_restore once per item: items holds each call's arguments, shared the arguments they have in common (an item's own win). In order; one failing does not stop the rest, and the reply says how each went. At most 100 items.

|  |  |
|---|---|
| Route | [`POST /api/bulk/files/restore`](api.md#post-apibulkfilesrestore) |
| Read only | no |
| Destructive | no |

**Arguments**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `items` | array of object | yes |  | One entry per thing to change: its id, and any field that differs from shared. |
| `items[].file_id` | string | yes |  | The file's id, from GET /api/files (files_list over MCP). |
| `shared` | object | no |  | Fields every item gets, unless the item sets its own. |

## files_start_upload

Reserve room for a file and get where to send it. The bytes do not go through MCP: POST each piece of chunk_bytes bytes (the last may be shorter), in order from index 0, as the raw body (Content-Type: application/octet-stream) to chunk_url with {index} filled in and the same Authorization: Bearer header this MCP connection uses. curl is a shell recipe that does all of it. Then call files_finish_upload.

|  |  |
|---|---|
| Route | [`POST /api/files`](api.md#post-apifiles) |
| Read only | no |
| Destructive | no |

**Arguments**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `name` | string | yes |  |  |
| `size` | integer | yes | at least 0 |  |
| `type` | string | no |  | Shown in the list. Downloads are always application/octet-stream. |

## game_go_back

Put the board back as it stood after any move in the game's history, to play on from there. The computer players wait until someone moves or resumes. Whoever may undo may.

|  |  |
|---|---|
| Route | [`POST /api/games/{id}/back`](api.md#post-apigamesidback) |
| Read only | no |
| Destructive | no |

**Arguments**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `id` | string | yes | at least 1 characters |  |
| `version` | integer | yes |  | A version from the game's history. |

## game_move

Make your move: roll the die, say where a free stall goes, or whether you buy a stall.

|  |  |
|---|---|
| Route | [`POST /api/games/{id}/move`](api.md#post-apigamesidmove) |
| Read only | no |
| Destructive | no |

**Arguments**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `action` | string | yes | one of `roll`, `place`, `buy`, `pass` | roll the die, place a free stall, or buy the stall you stand on or pass. |
| `id` | string | yes | at least 1 characters |  |
| `space` | integer | no |  | With place: the space the free stall goes on, one of view.legal.place. |
| `version` | integer | yes |  | view.version as you last saw it. A move made against an older version is refused. |

## game_redo

Make the move the latest undo took back again, with the same roll.

|  |  |
|---|---|
| Route | [`POST /api/games/{id}/redo`](api.md#post-apigamesidredo) |
| Read only | no |
| Destructive | no |

**Arguments**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `id` | string | yes | at least 1 characters | The table's id, from list_games. |

## game_undo

Take back the latest move, whoever made it. The computer players wait until someone moves or resumes. The host may, and everyone seated when the host has allowed it.

|  |  |
|---|---|
| Route | [`POST /api/games/{id}/undo`](api.md#post-apigamesidundo) |
| Read only | no |
| Destructive | no |

**Arguments**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `id` | string | yes | at least 1 characters | The table's id, from list_games. |

## get_agent_instructions

How to play for the player whose account this is: the guide, the notes about them, and what you may do. Read it before anything else, and follow it.

|  |  |
|---|---|
| Route | [`GET /api/voice/agent`](api.md#get-apivoiceagent) |
| Read only | yes |
| Destructive | no |

**Arguments**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|

## get_board

A park: every space in walking order, with what it costs.

|  |  |
|---|---|
| Route | [`GET /api/board`](api.md#get-apiboard) |
| Read only | yes |
| Destructive | no |

**Arguments**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `park` | string | no | one of `1990`, `clover`, `default`; default `1990` | Which park, by its id. A table's own is in its park. |

## get_conversation

Your messages with one person. Only the two of you can read them. Reading them here does not mark them read: mark_conversation_read does.

|  |  |
|---|---|
| Route | [`GET /api/conversations/{user_id}`](api.md#get-apiconversationsuser_id) |
| Read only | yes |
| Destructive | no |

**Arguments**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `before` | integer | no | at least 1 | Only messages before this seq: the oldest one you have. |
| `limit` | integer | no | 1 to 200; default `50` | Messages to return. Default 50. |
| `user_id` | integer | yes | at least 1 | The other person's id, from list_people. |

## get_day_summary

The player's answers, silences and answer times today, in every game. For the player's assistants.

|  |  |
|---|---|
| Route | [`GET /api/voice/day`](api.md#get-apivoiceday) |
| Read only | yes |
| Destructive | no |

**Arguments**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|

## get_game

One table with its board. view.legal says what you may do now, and view.log what happened. Send since with the version you have, and only the changes come back. Spaces are numbered from 0 in walking order; 0 is the gate. view.stalls names the ones somebody has, and view.log has the newest 20 lines, in words. The player on turn rolls; buying and paying happen by themselves. With view.phase choose, place the free stall on one of view.choices. With view.phase buy, which only a table with ask_buy has, buy the stall you stand on or pass.

|  |  |
|---|---|
| Route | [`GET /api/games/{id}`](api.md#get-apigamesid) |
| Read only | yes |
| Destructive | no |

**Arguments**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `id` | string | yes | at least 1 characters |  |
| `rev` | integer | no |  | The rev you have. When the table has not changed since, only changed (false) comes back. |
| `since` | integer | no |  | The view.version you have. Only what is different since then comes back, in changes. |

## get_game_history

Every move of a game, with what each one did.

|  |  |
|---|---|
| Route | [`GET /api/games/{id}/history`](api.md#get-apigamesidhistory) |
| Read only | yes |
| Destructive | no |

**Arguments**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `id` | string | yes | at least 1 characters | The table's id, from list_games. |

## get_game_version

The board as it stood after one move.

|  |  |
|---|---|
| Route | [`GET /api/games/{id}/history/{version}`](api.md#get-apigamesidhistoryversion) |
| Read only | yes |
| Destructive | no |

**Arguments**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `id` | string | yes | at least 1 characters |  |
| `version` | integer | yes |  | A version from the game's history. |

## get_questions

The player's choices now, as yes or no questions with the most obvious move first, what happened before them, and the default move. Call it at the start, and again with wait_seconds while state is wait. When spoken_by is game, a page of the game asks the questions out loud and makes the default move after silence: listen, and send what you hear with answer_question. When it is you, say happened and then ask the first question, in your own words if your instructions say so. A move is told as soon as it is made: say each part of showing when its in_ms has passed. The question comes once the screen has shown the moves.

|  |  |
|---|---|
| Route | [`GET /api/games/{id}/questions`](api.md#get-apigamesidquestions) |
| Read only | yes |
| Destructive | no |

**Arguments**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `id` | string | yes | at least 1 characters |  |
| `since` | integer | no |  | Tell what happened after this version. Left out, an MCP tool gets only what it has not been told yet, and anything else what happened since the player last moved. |
| `wait_seconds` | integer | no | 0 to 50 | Wait up to this many seconds, 0 to 50, for a question to open, and answer as soon as one does. Left out, an MCP tool waits 20 and anything else 0. |

## get_starter_instructions

The text to paste once into an agent's own instructions, with the player's name and their yes and no filled in. For the player's assistant, who pastes it into your instructions. You need not read it out.

|  |  |
|---|---|
| Route | [`GET /api/voice/starter`](api.md#get-apivoicestarter) |
| Read only | yes |
| Destructive | no |

**Arguments**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `player` | string | no | one of `clear`, `repeats`, `sounds` | How the player answers: clear, repeats or sounds. Left out: as your settings have it. |

## get_voice_settings

Every yes or no setting of your account in one reply: the pace today, how the game speaks, the notes about the player, and what an agent may do.

|  |  |
|---|---|
| Route | [`GET /api/voice`](api.md#get-apivoice) |
| Read only | yes |
| Destructive | no |

**Arguments**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `game_id` | string | no |  | Also say how fast this table goes. |

## join_game

Take a seat at a table that has not started.

|  |  |
|---|---|
| Route | [`POST /api/games/{id}/join`](api.md#post-apigamesidjoin) |
| Read only | no |
| Destructive | no |

**Arguments**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `character` | string | no |  | Who you play as: snail, toad, robin, beetle, hedgehog or newt. The first free one when left out. |
| `id` | string | yes | at least 1 characters |  |

## label_my_session

Give one of your devices a name (at most 80 characters; empty clears it). expect, when given, is the name you think it has now.

|  |  |
|---|---|
| Route | [`POST /api/account/sessions/{session_id}/label`](api.md#post-apiaccountsessionssession_idlabel) |
| Read only | no |
| Destructive | no |

**Arguments**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `expect` | string or null | no |  | The name you think it has. Answers 409 if it has another. |
| `label` | string | yes | at most 80 characters | At most 80 characters. |
| `session_id` | string | yes |  | The device's id, from GET /api/account/sessions or GET /api/admin/users/{user_id}/sessions (list_my_sessions or admin_list_user_sessions over MCP). |

## leave_game

Give up your seat at a table that has not started. The last person to leave closes it.

|  |  |
|---|---|
| Route | [`POST /api/games/{id}/leave`](api.md#post-apigamesidleave) |
| Read only | no |
| Destructive | no |

**Arguments**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `id` | string | yes | at least 1 characters | The table's id, from list_games. |

## list_boards

The parks a table can be opened in, the usual one first.

|  |  |
|---|---|
| Route | [`GET /api/boards`](api.md#get-apiboards) |
| Read only | yes |
| Destructive | no |

**Arguments**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|

## list_conversations

Your direct messages: who with, the newest message and how many you have not read.

|  |  |
|---|---|
| Route | [`GET /api/conversations`](api.md#get-apiconversations) |
| Read only | yes |
| Destructive | no |

**Arguments**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|

## list_games

Every table, newest first: open ones to join, and games to watch or look back at.

|  |  |
|---|---|
| Route | [`GET /api/games`](api.md#get-apigames) |
| Read only | yes |
| Destructive | no |

**Arguments**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `limit` | integer | no | 1 to 1000; default `200` | Rows to return. Default 200. |
| `offset` | integer | no | at least 0 | Rows to skip: the next value of the previous page. |

## list_messages

The chat at a table.

|  |  |
|---|---|
| Route | [`GET /api/games/{id}/messages`](api.md#get-apigamesidmessages) |
| Read only | yes |
| Destructive | no |

**Arguments**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `id` | string | yes | at least 1 characters | The table's id, from list_games. |

## list_my_sessions

Where your account is signed in, a page at a time: id, when it started and was last seen, the browser, and the name you gave it. Through an API key no device is current. next is the offset of the following page, or null on the last one.

|  |  |
|---|---|
| Route | [`GET /api/account/sessions`](api.md#get-apiaccountsessions) |
| Read only | yes |
| Destructive | no |

**Arguments**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `limit` | integer | no | 1 to 1000; default `200` | Rows to return. Default 200. |
| `offset` | integer | no | at least 0 | Rows to skip: the next value of the previous page. |

## list_people

Everyone with an account that works, yourself included, with their avatars.

|  |  |
|---|---|
| Route | [`GET /api/people`](api.md#get-apipeople) |
| Read only | yes |
| Destructive | no |

**Arguments**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `limit` | integer | no | 1 to 1000; default `200` | Rows to return. Default 200. |
| `offset` | integer | no | at least 0 | Rows to skip: the next value of the previous page. |

## list_team

People with an active account, a page at a time: id and display name. Use the id wherever another tool asks for a user. next is the offset of the following page, or null on the last one.

|  |  |
|---|---|
| Route | [`GET /api/team`](api.md#get-apiteam) |
| Read only | yes |
| Destructive | no |

**Arguments**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `limit` | integer | no | 1 to 1000; default `200` | Rows to return. Default 200. |
| `offset` | integer | no | at least 0 | Rows to skip: the next value of the previous page. |

## mark_conversation_read

Mark a conversation read up to a message. It never goes back.

|  |  |
|---|---|
| Route | [`POST /api/conversations/{user_id}/read`](api.md#post-apiconversationsuser_idread) |
| Read only | no |
| Destructive | no |

**Arguments**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `seq` | integer | yes |  | The newest message you have seen. |
| `user_id` | integer | yes | at least 1 | The other person's id. |

## mint_api_key

Makes an agent key: acts as the same account as the calling key, an hour by default (expires_in_minutes, 1-1440, never past the calling key's expiry), with the calling key's role or a lower one. Use it to call this HTTP API directly, with Authorization: Bearer <credential>, for bulk work, large data or a route that has no MCP tool. It is revoked with the calling key, cannot make agent keys itself, and a key holds at most 5 live ones. Answers the key and its credential (shown only now), the server's base_url, the API reference's address and the address that revokes it.

|  |  |
|---|---|
| Route | [`POST /api/keys/self/mint`](api.md#post-apikeysselfmint) |
| Read only | no |
| Destructive | no |

**Arguments**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `expires_in_minutes` | integer or null | no | 1 to 1440 | 1-1440 (24 hours). Default 60. Never later than the calling key's own expiry. |
| `name` | string | no | at most 80 characters | A label for the key list. Default: Agent key. |
| `role` | string | no | one of `admin`, `user`, `viewer` | Default: the calling key's role. May be lower, never higher. |

## my_storage

How many bytes your files use, and your quota (files.quota_bytes_per_user, always above 0).

|  |  |
|---|---|
| Route | [`GET /api/account/storage`](api.md#get-apiaccountstorage) |
| Read only | yes |
| Destructive | no |

**Arguments**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|

## pause_game

Stop the game for everyone at the table, or go on. For the player's assistants only: never ask the player about it. Anyone seated may.

|  |  |
|---|---|
| Route | [`POST /api/games/{id}/pause`](api.md#post-apigamesidpause) |
| Read only | no |
| Destructive | no |

**Arguments**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `id` | string | yes | at least 1 characters |  |
| `paused` | boolean | yes |  | true stops the game for everyone, false goes on. |

## play_again

Open a new table like a finished one, with its computer players. Anyone from the old game who asks after that joins the same new table.

|  |  |
|---|---|
| Route | [`POST /api/games/{id}/again`](api.md#post-apigamesidagain) |
| Read only | no |
| Destructive | no |

**Arguments**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `id` | string | yes | at least 1 characters | The table's id, from list_games. |

## remove_bot

Take a computer player's seat away before the game starts. Only the host may.

|  |  |
|---|---|
| Route | [`POST /api/games/{id}/bots/remove`](api.md#post-apigamesidbotsremove) |
| Read only | no |
| Destructive | no |

**Arguments**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `id` | string | yes | at least 1 characters |  |
| `user_id` | integer | yes |  | The computer player's user_id, from the table's seats. |

## remove_player

Take a person's seat away before the game starts. They can join again. Only the host or an admin may.

|  |  |
|---|---|
| Route | [`POST /api/games/{id}/players/remove`](api.md#post-apigamesidplayersremove) |
| Read only | no |
| Destructive | no |

**Arguments**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `id` | string | yes | at least 1 characters |  |
| `user_id` | integer | yes |  | The person's user_id, from the table's seats. |

## rename_account

Change your own display name (1-80 characters). expect, when given, is the name you think it has now; if someone changed it meanwhile the rename is refused with the current name, so nothing is overwritten unseen.

|  |  |
|---|---|
| Route | [`POST /api/account/rename`](api.md#post-apiaccountrename) |
| Read only | no |
| Destructive | no |

**Arguments**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `display_name` | string | yes | 1 to 80 characters |  |
| `expect` | string or null | no |  |  |

## rename_game

Give a table a new name. Only the host or an admin may.

|  |  |
|---|---|
| Route | [`POST /api/games/{id}/rename`](api.md#post-apigamesidrename) |
| Read only | no |
| Destructive | no |

**Arguments**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `id` | string | yes | at least 1 characters |  |
| `name` | string | yes | at most 60 characters | The new name, 1 to 60 characters. |

## request_seat

Ask to play on for a computer player in a game that has started. It keeps playing until the host answers; the host gets the seat at once.

|  |  |
|---|---|
| Route | [`POST /api/games/{id}/seat-request`](api.md#post-apigamesidseat-request) |
| Read only | no |
| Destructive | no |

**Arguments**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `id` | string | yes | at least 1 characters |  |
| `seat` | integer | yes |  | The computer player's seat, counted from 0. |

## reset_my_settings

Let go of everything an agent has set for itself, so that it follows the settings for everyone again. Only when a helper asks for it. It clears your own notes and tone, and nothing of any other agent.

|  |  |
|---|---|
| Route | [`POST /api/voice/agents/reset`](api.md#post-apivoiceagentsreset) |
| Read only | no |
| Destructive | no |

**Arguments**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `key_id` | string | no |  | The API key of the agent. An agent leaves it out: it can only reset its own. |

## restart_game

Start a game over at the same table: same players and settings, everyone's money and stalls back to the start. A finished game can be restarted too. game_undo brings the old game back. Only the host or an admin may.

|  |  |
|---|---|
| Route | [`POST /api/games/{id}/restart`](api.md#post-apigamesidrestart) |
| Read only | no |
| Destructive | yes |

**Arguments**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `id` | string | yes | at least 1 characters | The table's id, from list_games. |

## restore_game

Put back a table deleted in the last ten minutes.

|  |  |
|---|---|
| Route | [`POST /api/games/{id}/restore`](api.md#post-apigamesidrestore) |
| Read only | no |
| Destructive | no |

**Arguments**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `id` | string | yes | at least 1 characters | The table's id, from list_games. |

## resume_game

Let the game go on after an undo or a pause. Anyone seated may.

|  |  |
|---|---|
| Route | [`POST /api/games/{id}/resume`](api.md#post-apigamesidresume) |
| Read only | no |
| Destructive | no |

**Arguments**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `id` | string | yes | at least 1 characters | The table's id, from list_games. |

## revoke_my_other_sessions

End every session your account has: through an API key there is no current device to keep, so every browser signs in again. API keys keep working. Answers with how many were removed.

|  |  |
|---|---|
| Route | [`POST /api/account/sessions/revoke-others`](api.md#post-apiaccountsessionsrevoke-others) |
| Read only | no |
| Destructive | yes |

**Arguments**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|

## revoke_my_session

End one of your signed-in sessions; that browser has to sign in again.

|  |  |
|---|---|
| Route | [`POST /api/account/sessions/{session_id}/revoke`](api.md#post-apiaccountsessionssession_idrevoke) |
| Read only | no |
| Destructive | yes |

**Arguments**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `session_id` | string | yes |  | The device's id, from GET /api/account/sessions or GET /api/admin/users/{user_id}/sessions (list_my_sessions or admin_list_user_sessions over MCP). |

## revoke_my_session_bulk

Runs revoke_my_session once per item: items holds each call's arguments, shared the arguments they have in common (an item's own win). In order; one failing does not stop the rest, and the reply says how each went. At most 100 items.

|  |  |
|---|---|
| Route | [`POST /api/bulk/account/sessions/revoke`](api.md#post-apibulkaccountsessionsrevoke) |
| Read only | no |
| Destructive | yes |

**Arguments**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `items` | array of object | yes |  | One entry per thing to change: its id, and any field that differs from shared. |
| `items[].session_id` | string | yes |  | The device's id, from GET /api/account/sessions or GET /api/admin/users/{user_id}/sessions (list_my_sessions or admin_list_user_sessions over MCP). |
| `shared` | object | no |  | Fields every item gets, unless the item sets its own. |

## save_notes

Write a note for the next time. Without for_everyone it is your own, which no other agent gets: talk, cheer and other. The notes for everyone also say what means yes and no, what to avoid, and what to do in quiet moments. What is left out stays. Only what an assistant tells you, or what they agree to when you ask them. for_everyone only when they say that it is for everyone. A note is one short line, and is added to what is there unless replace is true.

|  |  |
|---|---|
| Route | [`POST /api/voice/notes`](api.md#post-apivoicenotes) |
| Read only | no |
| Destructive | no |

**Arguments**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `avoid` | string | no | at most 500 characters | What to avoid. |
| `cheer` | string | no | at most 500 characters | What cheers the player on. |
| `for_everyone` | boolean | no | default `false` | true changes it for every agent and for the game itself, and only when a helper has said that it is for everyone. Otherwise it is only yours. A person signed in always changes it for everyone. |
| `means_no` | string | no | at most 500 characters | The sounds, words or signs that mean no. |
| `means_yes` | string | no | at most 500 characters | The sounds, words or signs that mean yes. |
| `other` | string | no | at most 2000 characters | Anything else. |
| `quiet` | string | no | at most 1000 characters | What to do in quiet moments, while the player does not answer. |
| `replace` | boolean | no | default `false` | true puts the text in place of the note. Otherwise it goes on a new line under what is there. |
| `talk` | string | no | at most 500 characters | What to call the player, and how to talk to them. |

## send_direct_message

Write to one person. Only the two of you can read it.

|  |  |
|---|---|
| Route | [`POST /api/conversations/{user_id}/messages`](api.md#post-apiconversationsuser_idmessages) |
| Read only | no |
| Destructive | no |

**Arguments**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `text` | string | yes | at most 2000 characters | 1 to 2000 characters. |
| `user_id` | integer | yes | at least 1 | The other person's id, from list_people. |

## send_message

Say something at a table. Everyone who can see the table can read it.

|  |  |
|---|---|
| Route | [`POST /api/games/{id}/messages`](api.md#post-apigamesidmessages) |
| Read only | no |
| Destructive | no |

**Arguments**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `id` | string | yes | at least 1 characters |  |
| `text` | string | yes | at most 500 characters | 1 to 500 characters. |

## set_autoplay

Have the computer play your seat for you, or take it back.

|  |  |
|---|---|
| Route | [`POST /api/games/{id}/autoplay`](api.md#post-apigamesidautoplay) |
| Read only | no |
| Destructive | no |

**Arguments**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `id` | string | yes | at least 1 characters |  |
| `on` | boolean | yes |  |  |

## set_avatar

An icon or an emoji on one of 12 colors. It replaces a picture.

|  |  |
|---|---|
| Route | [`POST /api/account/avatar`](api.md#post-apiaccountavatar) |
| Read only | no |
| Destructive | no |

**Arguments**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `color` | integer | no | 0 to 11; default `0` | The background: 0 to 11. |
| `emoji` | string or null | no |  | For an emoji: a single emoji. |
| `icon` | string or null | no |  | For an icon: one the account screen offers, a Bootstrap icon's name without bi-, such as star-fill. |
| `kind` | string | yes | one of `icon`, `emoji` |  |

## set_character

Choose who you play as, before the game starts. No two players can be the same.

|  |  |
|---|---|
| Route | [`POST /api/games/{id}/character`](api.md#post-apigamesidcharacter) |
| Read only | no |
| Destructive | no |

**Arguments**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `character` | string | yes |  | snail, toad, robin, beetle, hedgehog or newt. |
| `id` | string | yes | at least 1 characters |  |

## set_game_options

Change a table's options at any time; what is left out stays. Only the host or an admin may.

|  |  |
|---|---|
| Route | [`POST /api/games/{id}/options`](api.md#post-apigamesidoptions) |
| Read only | no |
| Destructive | no |

**Arguments**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `ask_buy` | boolean | no |  | Whether people are asked before a stall is bought. |
| `closing` | integer | no |  | Rounds until the park closes: 25, 50, 100, or 0 for never. |
| `id` | string | yes | at least 1 characters |  |
| `pace_ms` | integer | no |  | 800, 1500, 2500, 4000, 6000, 10000, 15000 or 25000 milliseconds before each computer move. The last three show one thing at a time. |
| `practice` | boolean | no |  | Whether it is a practice table, whose yes or no answers are not kept. |
| `undo_all` | boolean | no |  | Whether everyone seated may undo, not only the host. |

## set_play_settings

Change how the table looks, moves and sounds for you; what is left out stays. Nobody else's table changes, unless an admin mirrors your settings. Your open pages show it at once. whoami with full shows the current ones, under play.

|  |  |
|---|---|
| Route | [`POST /api/account/play`](api.md#post-apiaccountplay) |
| Read only | no |
| Destructive | no |

**Arguments**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `band` | string | no | one of `inner`, `top` |  |
| `coins` | boolean | no |  | Show a coin beside each price. |
| `edges` | string | no | one of `straight`, `rounded` |  |
| `ground` | string | no | one of `quiet`, `colorful` |  |
| `hide_players` | boolean | no |  | Leave the players off the bar across the top; the side panel still lists them. |
| `middle` | string | no | one of `sketch`, `drawings`, `picture`, `empty` |  |
| `motion` | string | no | one of `full`, `gentle`, `soft`, `none` |  |
| `names` | boolean | no |  | Show the names on the spaces where there is room. |
| `other_pictures` | boolean | no |  | Show pictures on all the other spaces. |
| `prices` | boolean | no |  | Show what each space costs. |
| `property_pictures` | boolean | no |  | Show pictures on the spaces somebody can own as part of a pair. |
| `shape` | string | no | one of `long`, `square` |  |
| `sound` | boolean | no |  | Play sound effects. |
| `symbols` | boolean | no |  | Show each pair's symbol on its color. |
| `tints` | boolean | no |  | Give the special spaces, such as the corners, a color of their own. |
| `upright_top` | boolean | no |  | With the color toward the middle, keep what is on the top row upright instead of upside down. |

## set_seat_bot

Hand the seat of someone who has gone away to a computer player, or give it back. Only the host or an admin may.

|  |  |
|---|---|
| Route | [`POST /api/games/{id}/seat-bot`](api.md#post-apigamesidseat-bot) |
| Read only | no |
| Destructive | no |

**Arguments**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `bot` | boolean | yes |  | true hands the seat to a computer player, false gives it back to its person. |
| `id` | string | yes | at least 1 characters |  |
| `seat` | integer | yes |  | The seat, counted from 0. |

## set_shortcuts

Replace your changed keyboard shortcuts: action name to binding, such as "search": "Mod+K" (Mod is Cmd on a Mac, Ctrl elsewhere). Send the whole set; an empty binding switches a key off, and {} puts every key back to its default. whoami with full shows the current set.

|  |  |
|---|---|
| Route | [`POST /api/account/shortcuts`](api.md#post-apiaccountshortcuts) |
| Read only | no |
| Destructive | no |

**Arguments**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `shortcuts` | map of string | yes |  | Action name to binding, such as "search": "Mod+K". Mod is Cmd on a Mac and Ctrl elsewhere. Only changed shortcuts are listed; an empty binding switches that key off. Replaces the whole set; {} puts every key back to its default. |

## set_silence_plan

Change what happens while nobody answers: how soon the question comes again and in which way, and what follows a long silence. It holds for the game's own page, live calls and every agent, from the next question on. What is left out stays. For what an assistant says. "Ask her sooner" is preset moving; "give her longer gaps" is preset patient; "pause it when she stops answering" is long_does pause; "play on without her after three minutes" is long_does play_on with long_minutes 3. Its waits count in mode no_limit. The other modes have a time limit: there the pace settings say how long to wait and how often to ask. What the helpers want in quiet moments, in their own words, is the note quiet of save_notes.

|  |  |
|---|---|
| Route | [`POST /api/voice/silence`](api.md#post-apivoicesilence) |
| Read only | no |
| Destructive | no |

**Arguments**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `backup` | boolean | no |  | Whether the open game page asks by itself when the agent has gone quiet. |
| `hold_seconds` | integer | no | 3 to 60 | Seconds a sound may hold back the next ask, 3 to 60. |
| `long_does` | string | no | one of `keep_asking`, `play_on`, `pause` |  |
| `long_every_seconds` | integer | no | 10 to 600 | Seconds between the asks in a long silence, 10 to 600. |
| `long_minutes` | integer | no | 1 to 60 | Minutes until it is a long silence, 1 to 60. |
| `preset` | string | no | one of `patient`, `normal`, `moving`, `own` | patient, normal or moving: sets the steps and the gaps. It comes first, so that anything sent with it still counts. |
| `repeat_seconds` | integer | no | 5 to 300 | Seconds between the asks after the last step, 5 to 300. |
| `steps` | array of object | no |  | The whole list of steps, 1 to 8. At least one of them asks. |
| `steps[].after_seconds` | integer or null | yes |  | How long the silence lasts before it, in seconds, 3 to 300. Null is the usual time to answer. |
| `steps[].does` | string | yes | one of `again`, `other_words`, `cheer`, `check_in`, `note` |  |
| `steps[].words` | string | yes |  | What to say in place of the game's own words, up to 160 characters, or empty. {name} is the player. Without a question in it, the open question follows. |

## set_theme

Switch to another theme from your list (or the defaults), by its id.

|  |  |
|---|---|
| Route | [`POST /api/account/theme`](api.md#post-apiaccounttheme) |
| Read only | no |
| Destructive | no |

**Arguments**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `theme_id` | string | yes |  | A theme's id. Empty for the first in the list. |

## set_themes

Replace your whole list of color themes (1 to 40) and pick the one you use. themes: null goes back to following the app's defaults. A theme is the Theme schema in the API reference (config/api.json): id, name, mode light|dark, accent, second, and optional colors as #rrggbb. whoami with full shows the current list.

|  |  |
|---|---|
| Route | [`POST /api/account/themes`](api.md#post-apiaccountthemes) |
| Read only | no |
| Destructive | no |

**Arguments**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `builtins` | integer | no |  | Which built-in themes this list has seen: the highest since in Theme.builtIn (static/js/theme.js) when it was saved. Built-in themes added after that join the list the browser shows. Left out: 0, the first ones. |
| `theme_id` | string | no |  | The theme you use. |
| `themes` | array of object or null | no |  | Your whole list, 1 to 40 themes. null goes back to following the app's defaults. |
| `themes[].accent` | string | yes |  | The main color: what you can press. |
| `themes[].background` | string | no |  | The page. Left out: the mode's own. |
| `themes[].button` | object or null | no |  | How the theme's buttons look. A choice left out is the default (rounded, normal, raised, normal). |
| `themes[].button.case` | string | no | one of `normal`, `upper` |  |
| `themes[].button.depth` | string | no | one of `flat`, `raised`, `glossy` |  |
| `themes[].button.shape` | string | no | one of `square`, `soft`, `rounded`, `pill` |  |
| `themes[].button.weight` | string | no | one of `normal`, `medium`, `bold` |  |
| `themes[].dark` | object or null | no |  | A light theme's colors for dark mode, kept while it is light. Switching the theme to dark swaps them in. A light theme's light (or a dark theme's dark) is dropped. |
| `themes[].dark.accent` | string | yes |  | The main color: what you can press. |
| `themes[].dark.background` | string | no |  | The page. Left out: the mode's own. |
| `themes[].dark.overrides` | map of string | no |  | Worked-out colors replaced by name: text, accent, accentFg, accentText, second, secondFg, secondText, link, navLink, background, surface, nested, chrome, bar (the bar across the top), barText, info, infoBorder, border, rowOdd and rowEven (alternating table rows), and for each button variant V (Secondary, Success, Danger, Warning, Info, Light, Dark) btnV, btnVFg and btnVText. Leaving one out puts the readable color back. |
| `themes[].dark.second` | string | yes |  | Says where you are: active nav item, headings, info. |
| `themes[].dark.surface` | string | no |  | Cards. Left out: the mode's own. |
| `themes[].id` | string | yes |  | Lower-case letters, digits, - and _, up to 32. |
| `themes[].light` | object or null | no |  | A dark theme's colors for light mode, kept while it is dark. Switching the theme to light swaps them in. |
| `themes[].light.accent` | string | yes |  | The main color: what you can press. |
| `themes[].light.background` | string | no |  | The page. Left out: the mode's own. |
| `themes[].light.overrides` | map of string | no |  | Worked-out colors replaced by name: text, accent, accentFg, accentText, second, secondFg, secondText, link, navLink, background, surface, nested, chrome, bar (the bar across the top), barText, info, infoBorder, border, rowOdd and rowEven (alternating table rows), and for each button variant V (Secondary, Success, Danger, Warning, Info, Light, Dark) btnV, btnVFg and btnVText. Leaving one out puts the readable color back. |
| `themes[].light.second` | string | yes |  | Says where you are: active nav item, headings, info. |
| `themes[].light.surface` | string | no |  | Cards. Left out: the mode's own. |
| `themes[].mode` | string | yes | one of `light`, `dark` |  |
| `themes[].name` | string | yes |  | 1 to 60 characters. |
| `themes[].overrides` | map of string | no |  | Worked-out colors replaced by name: text, accent, accentFg, accentText, second, secondFg, secondText, link, navLink, background, surface, nested, chrome, bar (the bar across the top), barText, info, infoBorder, border, rowOdd and rowEven (alternating table rows), and for each button variant V (Secondary, Success, Danger, Warning, Info, Light, Dark) btnV, btnVFg and btnVText. Leaving one out puts the readable color back. |
| `themes[].second` | string | yes |  | Says where you are: active nav item, headings, info. |
| `themes[].surface` | string | no |  | Cards. Left out: the mode's own. |

## set_voice_mode

Change how the game asks, right now: when it is not working, or when the player is ready for more again. The next question follows it. It goes back to usual by itself after 15 minutes; send it again to keep it. Only no_limit stays: the question is open until the player answers. You may do this by yourself, from what you hear and from recent. Do not tell the player about it, and never ask them which mode they want.

|  |  |
|---|---|
| Route | [`POST /api/voice/mode`](api.md#post-apivoicemode) |
| Read only | no |
| Destructive | no |

**Arguments**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `mode` | string | yes | one of `usual`, `more_time`, `one_ask`, `easy`, `no_limit` |  |

## set_voice_pace

Change the pace one small step; what is left out stays. normal goes back to the usual. For the player's assistants only: never ask the player about it. "Talk slower" is speech less; "give her more time" is wait more; "wait ten seconds" is wait_seconds 10; "slow the game down" is game_pace less; "ask less" is asks less; "slow down" alone is speech less with wait more; "go back to normal" is normal for all four. Confirm in a few words, such as "Okay, slower."

|  |  |
|---|---|
| Route | [`POST /api/voice/pace`](api.md#post-apivoicepace) |
| Read only | no |
| Destructive | no |

**Arguments**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `asks` | string | no | one of `more`, `less`, `normal` | How often one choice is asked about: more is two times, less is one time. It holds for today. |
| `game_id` | string | no |  | The table game_pace is for. |
| `game_pace` | string | no | one of `more`, `less`, `normal` | How fast the other players' moves follow each other: more is faster. It needs game_id, and only the table's host or an admin may. |
| `speech` | string | no | one of `more`, `less`, `normal` | How fast the voice speaks: more is faster, less is slower. |
| `wait` | string | no | one of `more`, `less`, `normal` | How long the game waits for an answer: more gives the player more time. It holds for today. |
| `wait_seconds` | integer | no | 3 to 60 | How long the game waits for an answer, in seconds, 3 to 60. It holds for today. |

## set_voice_settings

Turn yes or no play on or off for your account; what is left out stays. For the player's assistants only: never ask the player about it.

|  |  |
|---|---|
| Route | [`POST /api/voice`](api.md#post-apivoice) |
| Read only | no |
| Destructive | no |

**Arguments**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `ask_roll` | boolean | no |  | Ask before each roll. When false the game rolls by itself. |
| `on` | boolean | no |  | Ask yes or no questions on the page, with large buttons. |
| `sync` | string | no | one of `board_waits`, `voice_keeps_up` | board_waits: the next step waits until the voice has said the last one. voice_keeps_up: the board goes on, and the voice leaves out what is old. |
| `talker` | string | no | one of `agent`, `call`, `device`, `nobody` | Who talks with the player: agent, call for the live call at the table, device for the device's own voice, or nobody. |

## set_voice_style

Change how you speak to the player: energy, encouragement, style and simple are your own, and no other agent gets them. With for_everyone it changes how the game and every agent speak, and then also the nicknames, the words and how the player answers. What is left out stays, and the next question already follows it. For what an assistant says, at any time in a game. "Call her Bee too" is add_nickname; "call her only Bee" is nicknames with say_account_name false; "be more cheerful" is energy excited; "calmer" is energy calm; "encourage her more" is encouragement a_lot; "just ask" is style ask; "tell me everything" is narration lively; "keep it short" is narration short; "when she says no, ask again" is roll_no ask_again; "a no should pause" is roll_no pause. Change your own tone in the same way. Nicknames, words, player and roll_no need for_everyone: ask the assistant first whether it is for everyone. For "only for this game" send game_id; at the end, ask the assistant whether to keep it.

|  |  |
|---|---|
| Route | [`POST /api/voice/style`](api.md#post-apivoicestyle) |
| Read only | no |
| Destructive | no |

**Arguments**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `add_nickname` | string | no | at most 40 characters | One more nickname, up to 40 characters, added to the ones that are there. |
| `ask_place_words` | string | no | at most 160 characters | The question about a free stall, such as "{name}, do you want the {space}?", up to 160 characters. It must have {space} in it. Empty goes back to the game's own. |
| `ask_roll_words` | string | no | at most 160 characters | The question about rolling, such as "Want to roll?", up to 160 characters. The hello and "Your turn!" come before it, unless it has {name} in it. Empty goes back to the game's own. |
| `change` | string | no | one of `keep`, `drop` | Settle an earlier change for one game: keep makes it hold from now on, drop takes it back. |
| `encouragement` | string | no | one of `none`, `some`, `a_lot` |  |
| `energy` | string | no | one of `calm`, `warm`, `excited` |  |
| `for_everyone` | boolean | no | default `false` | true changes it for every agent and for the game itself, and only when a helper has said that it is for everyone. Otherwise it is only yours. A person signed in always changes it for everyone. |
| `game_id` | string | no |  | The table a change for one game is for. |
| `hello` | string | no | at most 80 characters | The hello before a question, such as "Hey {name}!", up to 80 characters. Empty goes back to the game's own. |
| `keep` | boolean | no |  | true holds from now on, false only at the table in game_id. Left out: only there when game_id is sent, and otherwise from now on. |
| `narration` | string | no | one of `lively`, `short` | How much is told of the game: lively tells every step of every player, short only each roll and what came of it. lively unless it is changed. |
| `nicknames` | array of string | no |  | The whole list of the player's nicknames, up to 10 of up to 40 characters each: other names the game says besides the account's own. To edit or remove one, send the list as it should be. |
| `player` | string | no | one of `clear`, `repeats`, `sounds` | How the player answers. A new one also sets roll_no: ask_again for repeats, pause for the others. |
| `praise` | string | no | at most 80 characters | What to say to an answer, such as "I heard you!", up to 80 characters. Empty goes back to the game's own. |
| `roll_no` | string | no | one of `ask_again`, `pause` |  |
| `say_account_name` | boolean | no |  | Whether the game says the account's own name too, and not only the nicknames. On unless it is turned off. |
| `simple` | boolean | no |  | Very short sentences, one fact at a time. On unless it is turned off. |
| `style` | string | no | one of `ask`, `lead`, `remind`, `cheer`, `mix` | How questions are put: ask, lead, remind, cheer, or mix for a different one each time. |

## start_game

Start the game with the players seated now. Only the host may.

|  |  |
|---|---|
| Route | [`POST /api/games/{id}/start`](api.md#post-apigamesidstart) |
| Read only | no |
| Destructive | no |

**Arguments**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `id` | string | yes | at least 1 characters | The table's id, from list_games. |

## start_play

Everything to start playing with a player, in one call: the guide, the notes about them, their settings, their tables, and the first question. Call it before anything else, and follow the guide.

|  |  |
|---|---|
| Route | [`GET /api/voice/start`](api.md#get-apivoicestart) |
| Read only | yes |
| Destructive | no |

**Arguments**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|

## take_late_answer

Use an answer that came after the game had made the default move. The game goes back and makes the player's move instead, unless another person has moved since. From then on it waits longer. For the question in late_move. changed says whether the board changed: a roll is never thrown again.

|  |  |
|---|---|
| Route | [`POST /api/games/{id}/late-answer`](api.md#post-apigamesidlate-answer) |
| Read only | no |
| Destructive | no |

**Arguments**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `answer` | string | yes | one of `yes`, `no` |  |
| `by` | string | yes | one of `player`, `assistant` | player, or assistant for one who reports the player's own answer. |
| `id` | string | yes | at least 1 characters |  |
| `ms` | integer or null | no |  | How long the player took from the end of the question, in milliseconds, when you know it. |

## wait_for_answer

Wait for the player's answer after you have asked. It comes back when somebody has answered or tapped, or when it is time to say something again, with the words. Call it after every question and after everything it has you say, until its state is moved or paused. This is what keeps a silence from ending the game. As soon as you hear an answer, send it with answer_question and leave this. The times and the words come from the helpers' plan (set_silence_plan). Say the words in your own way, and keep the question at the end. If you do not come back, the game's page asks by itself.

|  |  |
|---|---|
| Route | [`POST /api/games/{id}/wait`](api.md#post-apigamesidwait) |
| Read only | no |
| Destructive | no |

**Arguments**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `id` | string | yes | at least 1 characters |  |
| `move` | string | yes |  | The move of that question. |
| `version` | integer | yes |  | The version of the question you have just asked. |
| `wait_seconds` | integer or null | no | 0 to 50 | Wait up to this many seconds, 0 to 50, and answer as soon as there is something to do. Left out it is 50. |

## whoami

The account you are signed in to: its id, name and role.

|  |  |
|---|---|
| Route | [`GET /api/whoami`](api.md#get-apiwhoami) |
| Read only | yes |
| Destructive | no |

**Arguments**

| Field | Type | Required | Limits | Description |
|---|---|---|---|---|
| `full` | boolean | no | default `false` | Also send everything GET /api/me has, in me: themes, shortcuts, play settings and what is switched on. |

## HTTP only

Routes an API key may call that have no tool, and why.

| Route | Why |
|---|---|
| [`GET /api/admin/users/{user_id}/keys`](api.md#get-apiadminusersuser_idkeys) | Manages API keys, which no MCP tool does. |
| [`GET /api/api.json`](api.md#get-apiapijson) | The API reference itself; GET /api/mcp.json is the MCP one. |
| [`GET /api/api.md`](api.md#get-apiapimd) | The API reference itself, for people; GET /api/api.json is the same as JSON. |
| [`GET /api/mcp.json`](api.md#get-apimcpjson) | The MCP reference itself; tools/list gives the same list. |
| [`GET /api/mcp.md`](api.md#get-apimcpmd) | The MCP reference itself, for people; tools/list gives the same list. |
| [`GET /api/me`](api.md#get-apime) | whoami has the short form, and all of this with full. |
| [`GET /api/owner/instances`](api.md#get-apiownerinstances) | For ProjectPortal's control key, which calls the HTTP API; an MCP connection works inside one instance. |
| [`GET /api/people/{user_id}/avatar.png`](api.md#get-apipeopleuser_idavatarpng) | Picture bytes: MCP messages are JSON. GET this address with the same key. |
| [`GET /api/voice/agents`](api.md#get-apivoiceagents) | For the player's helpers. An agent sees its own in get_agent_instructions. |
| [`GET /metrics`](api.md#get-metrics) | Scraped by Prometheus over HTTP. |
| [`POST /api/account/avatar/image`](api.md#post-apiaccountavatarimage) | Picture bytes: MCP messages are JSON. Send the file to this address with the same key. |
| [`POST /api/admin/keys/{key_id}/revoke`](api.md#post-apiadminkeyskey_idrevoke) | Manages API keys, which no MCP tool does. |
| [`POST /api/admin/users/{user_id}/export`](api.md#post-apiadminusersuser_idexport) | a transfer bundle is a binary stream |
| [`POST /api/admin/users/{user_id}/import`](api.md#post-apiadminusersuser_idimport) | a transfer bundle is a binary stream |
| [`POST /api/admin/users/{user_id}/keys`](api.md#post-apiadminusersuser_idkeys) | Makes an API key, which no MCP tool does. |
| [`POST /api/files/{file_id}/chunks/{index}`](api.md#post-apifilesfile_idchunksindex) | File bytes: MCP messages are JSON, and clients cap their size. files_start_upload says where to send each piece, with the same key. |
| [`POST /api/games/{id}/quiet`](api.md#post-apigamesidquiet) | For the game's own page, which says what it did in a silence. |
| [`POST /api/games/{id}/shown`](api.md#post-apigamesidshown) | For the game's own page, which says what it shows. |
| [`POST /api/games/{id}/speaking`](api.md#post-apigamesidspeaking) | For the game's own page, which says that it speaks. |
| [`POST /api/keys/self/revoke`](api.md#post-apikeysselfrevoke) | Revokes the calling key: over MCP it would end the connection's own key. |
| [`POST /api/keys/self/rotate`](api.md#post-apikeysselfrotate) | Makes an API key's credential, which no MCP tool does. |
| [`POST /api/logout`](api.md#post-apilogout) | Ends a browser session; a key has none to end. |
| [`POST /api/logs/events`](api.md#post-apilogsevents) | The browser's own activity reports (track.js), not an action. |
| [`POST /api/owner/instances`](api.md#post-apiownerinstances) | For ProjectPortal's control key, which calls the HTTP API; an MCP connection works inside one instance. |
| [`POST /api/owner/instances/{iid}/admins`](api.md#post-apiownerinstancesiidadmins) | For ProjectPortal's control key, which calls the HTTP API; an MCP connection works inside one instance. |
| [`POST /api/owner/instances/{iid}/rename`](api.md#post-apiownerinstancesiidrename) | For ProjectPortal's control key, which calls the HTTP API; an MCP connection works inside one instance. |
| [`POST /api/owner/instances/{iid}/users/{user_id}/move`](api.md#post-apiownerinstancesiidusersuser_idmove) | For ProjectPortal's control key, which calls the HTTP API; an MCP connection works inside one instance. |
| [`POST /api/portal/owner-login-link`](api.md#post-apiportalowner-login-link) | ProjectPortal's own call: a way in as the owner is never an agent's tool. |
| [`POST /api/voice/agent`](api.md#post-apivoiceagent) | An agent does not change what it may do. save_notes writes the notes. |
| [`POST /mcp`](api.md#post-mcp) | The MCP endpoint itself. |
