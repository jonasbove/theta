-- The replay snapshot's DATA: backend/tools/seed-local plus
-- rust/scripts/replay/make-fixtures.mts, dumped by make-snapshot.sh.
-- Made-up people and groups only; the password hashes are of the public
-- seed password and the session hashes are under the published dev key.
-- Generated; do not edit. Loaded by setup-template.sh after db:migrate.
--
-- PostgreSQL database dump
--



SET statement_timeout = 0;
SET lock_timeout = 0;
SET idle_in_transaction_session_timeout = 0;
SET client_encoding = 'UTF8';
SET standard_conforming_strings = on;
SELECT pg_catalog.set_config('search_path', '', false);
SET check_function_bodies = false;
SET xmloption = content;
SET client_min_messages = warning;
SET row_security = off;

--
-- Data for Name: uploads; Type: TABLE DATA; Schema: public; Owner: -
--

INSERT INTO public.uploads (id, user_id, sha1, original_filename, url, extension, content_type, filesize, width, height, thumbnail_width, thumbnail_height, created_at, updated_at, scope_type, scope_id, status, host, external_id, bunny_first_resolution_at, reap_after, duration_seconds, square_at, waveform, wave_measured_at) VALUES
	(283347104875651, 972024867742770, '4d61ef2c0a3da111cf70baa35b9b45597e28dea0', 'gulerod.png', '/uploads/replay/replay-emoji-586247096632357-gulerod.png', 'png', 'image/png', 2048, 64, 64, NULL, NULL, '2026-12-07 16:24:21.101023+00', '2026-12-07 16:24:21.101023+00', 'legacy', NULL, 'ready', 'local', NULL, NULL, 'infinity', NULL, NULL, NULL, NULL),
	(471455966119117, 972024867742770, 'e8c6cae46d073561f594120bac37b9e6f1d1783c', 'vandkande.png', '/uploads/replay/replay-emoji-586247096632357-vandkande.png', 'png', 'image/png', 2048, 64, 64, NULL, NULL, '2026-12-07 16:24:21.104599+00', '2026-12-07 16:24:21.104599+00', 'legacy', NULL, 'ready', 'local', NULL, NULL, 'infinity', NULL, NULL, NULL, NULL),
	(973170833372261, 504181135021108, '121e5ab290e1c6b23a56ddc5e84434d84175de3a', 'gulerod.png', '/uploads/replay/replay-emoji-900194175677628-gulerod.png', 'png', 'image/png', 2048, 64, 64, NULL, NULL, '2026-12-07 16:24:21.106792+00', '2026-12-07 16:24:21.106792+00', 'legacy', NULL, 'ready', 'local', NULL, NULL, 'infinity', NULL, NULL, NULL, NULL),
	(629991902385337, 504181135021108, 'ef044981bdeb64c6d2480ef2fe5d956b11a7cdbc', 'gulerod.png', '/uploads/replay/replay-emoji-472045609247864-gulerod.png', 'png', 'image/png', 2048, 64, 64, NULL, NULL, '2026-12-07 16:24:21.109044+00', '2026-12-07 16:24:21.109044+00', 'legacy', NULL, 'ready', 'local', NULL, NULL, 'infinity', NULL, NULL, NULL, NULL),
	(479375954535551, 972024867742770, '046e69680b3f661f0081dc8ebfa725e9de8c6640', 'faelleshaven.jpg', '/uploads/replay/replay-cover-have.jpg', 'jpg', 'image/jpeg', 180000, 1600, 600, NULL, NULL, '2026-12-07 16:24:21.110725+00', '2026-12-07 16:24:21.110725+00', 'legacy', NULL, 'ready', 'local', NULL, NULL, NULL, NULL, NULL, NULL, NULL),
	(177673465885888, NULL, '29c2bc886e7b310eb0f1239f53939e338cb72033', 'replay-referater-1.pdf', '/uploads/replay/replay-referater-1.pdf', NULL, NULL, 1000, NULL, NULL, NULL, NULL, '2026-12-07 16:24:21.254135+00', '2026-12-07 16:24:21.254135+00', 'legacy', NULL, 'ready', 'local', NULL, NULL, NULL, NULL, NULL, NULL, NULL),
	(596527353660514, NULL, '4861999b61dd42ff1139657806101d9c1c05dff6', 'replay-referater-2.pdf', '/uploads/replay/replay-referater-2.pdf', NULL, NULL, 2000, NULL, NULL, NULL, NULL, '2026-12-07 16:24:21.254135+00', '2026-12-07 16:24:21.254135+00', 'legacy', NULL, 'ready', 'local', NULL, NULL, NULL, NULL, NULL, NULL, NULL),
	(489517085238377, NULL, '7e4d8d24fb1248ad6ee9210fd04302b820b82dc6', 'replay-vagtplaner-1.pdf', '/uploads/replay/replay-vagtplaner-1.pdf', NULL, NULL, 1000, NULL, NULL, NULL, NULL, '2026-12-07 16:24:21.254135+00', '2026-12-07 16:24:21.254135+00', 'legacy', NULL, 'ready', 'local', NULL, NULL, NULL, NULL, NULL, NULL, NULL),
	(443447308829801, NULL, '0c200c4b26a4e04e2cf1cb2de9c23a42ec37b291', 'replay-budget-1.pdf', '/uploads/replay/replay-budget-1.pdf', NULL, NULL, 1000, NULL, NULL, NULL, NULL, '2026-12-07 16:24:21.254135+00', '2026-12-07 16:24:21.254135+00', 'legacy', NULL, 'ready', 'local', NULL, NULL, NULL, NULL, NULL, NULL, NULL),
	(966410769028342, NULL, 'ee7f5e79185d9dcdb8e8ee6c5f0306974c06042a', 'replay-fortroligt-1.pdf', '/uploads/replay/replay-fortroligt-1.pdf', NULL, NULL, 1000, NULL, NULL, NULL, NULL, '2026-12-07 16:24:21.254135+00', '2026-12-07 16:24:21.254135+00', 'legacy', NULL, 'ready', 'local', NULL, NULL, NULL, NULL, NULL, NULL, NULL),
	(406423929431225, NULL, '1cf488aed65b97368d28ac1e48eda46e285198f9', 'replay-nøgleliste-1.pdf', '/uploads/replay/replay-nøgleliste-1.pdf', NULL, NULL, 1000, NULL, NULL, NULL, NULL, '2026-12-07 16:24:21.254135+00', '2026-12-07 16:24:21.254135+00', 'legacy', NULL, 'ready', 'local', NULL, NULL, NULL, NULL, NULL, NULL, NULL);


--
-- Data for Name: users; Type: TABLE DATA; Schema: public; Owner: -
--

INSERT INTO public.users (id, email, password_algorithm, password_hash, legacy_password_salt, legacy_password_iterations, password_changed_at, avatar_upload_id, active, staged, admin, moderator, suspended_at, suspended_till, last_seen_at, deleted_at, created_at, updated_at, first_name, last_name, is_bot, locale, can_invite, invited_by_id, invite_link_id, welcomed_at, theme, review_account, text_size, bold_text, high_contrast, dm_strangers_revoked) VALUES
	(699666696811555, 'jens@theta.test', 'argon2id', '$argon2id$v=19$m=65536,t=3,p=4$eVm8mu7ztWmnFsGGgSvrHQ$WEUy+SjSYTh/nwTa0agi0AAPNBrsgip1mTWsMGUImL4', NULL, NULL, '2026-12-07 16:24:16.686513+00', NULL, true, false, false, false, NULL, NULL, '2026-12-07 16:24:16.73+00', NULL, '2026-12-07 16:24:16.686513+00', '2026-12-07 16:24:16.73+00', 'Jens', 'Nielsen', false, NULL, true, NULL, NULL, NULL, NULL, false, NULL, NULL, NULL, false),
	(253696987362463, 'ole@theta.test', 'argon2id', '$argon2id$v=19$m=65536,t=3,p=4$eVm8mu7ztWmnFsGGgSvrHQ$WEUy+SjSYTh/nwTa0agi0AAPNBrsgip1mTWsMGUImL4', NULL, NULL, '2026-12-07 16:24:16.798107+00', NULL, true, false, false, false, NULL, NULL, '2026-12-07 16:24:16.843+00', NULL, '2026-12-07 16:24:16.798107+00', '2026-12-07 16:24:16.843+00', 'Ole', 'Pedersen', false, NULL, true, NULL, NULL, NULL, NULL, false, NULL, NULL, NULL, false),
	(815535209342132, 'soeren@theta.test', 'argon2id', '$argon2id$v=19$m=65536,t=3,p=4$eVm8mu7ztWmnFsGGgSvrHQ$WEUy+SjSYTh/nwTa0agi0AAPNBrsgip1mTWsMGUImL4', NULL, NULL, '2026-12-07 16:24:16.852907+00', NULL, true, false, false, false, NULL, NULL, '2026-12-07 16:24:16.898+00', NULL, '2026-12-07 16:24:16.852907+00', '2026-12-07 16:24:16.898+00', 'Søren', 'Madsen', false, NULL, true, NULL, NULL, NULL, NULL, false, NULL, NULL, NULL, false),
	(586989810046142, 'ida@theta.test', 'argon2id', '$argon2id$v=19$m=65536,t=3,p=4$UOly8NlxYdP3imuHVInXhw$AKvqpIVoox4TeXBKDaSRw2HPhZfGQqnRaxSEY8RhfqU', NULL, NULL, '2026-12-07 16:24:20.107465+00', NULL, true, false, false, false, NULL, NULL, NULL, NULL, '2026-12-07 16:24:20.107465+00', '2026-12-07 16:24:20.107465+00', 'Ida', 'Lund', false, NULL, true, NULL, NULL, NULL, NULL, false, NULL, NULL, NULL, false),
	(590508673303711, 'bent@theta.test', 'argon2id', '$argon2id$v=19$m=65536,t=3,p=4$UOly8NlxYdP3imuHVInXhw$AKvqpIVoox4TeXBKDaSRw2HPhZfGQqnRaxSEY8RhfqU', NULL, NULL, '2026-12-07 16:24:20.108876+00', NULL, true, false, false, false, NULL, NULL, NULL, NULL, '2026-12-07 16:24:20.108876+00', '2026-12-07 16:24:20.108876+00', 'Bent', 'Krogh', false, NULL, true, NULL, NULL, NULL, NULL, false, NULL, NULL, NULL, false),
	(126825772090483, 'erik@theta.test', 'argon2id', '$argon2id$v=19$m=65536,t=3,p=4$UOly8NlxYdP3imuHVInXhw$AKvqpIVoox4TeXBKDaSRw2HPhZfGQqnRaxSEY8RhfqU', NULL, NULL, '2026-12-07 16:24:20.110099+00', NULL, true, false, false, false, NULL, NULL, NULL, NULL, '2026-12-07 16:24:20.110099+00', '2026-12-07 16:24:20.110099+00', 'Erik', 'Dahl', false, NULL, true, NULL, NULL, NULL, NULL, false, NULL, NULL, NULL, false),
	(375119256474759, 'susanne@theta.test', 'argon2id', '$argon2id$v=19$m=65536,t=3,p=4$UOly8NlxYdP3imuHVInXhw$AKvqpIVoox4TeXBKDaSRw2HPhZfGQqnRaxSEY8RhfqU', NULL, NULL, '2026-12-07 16:24:20.111314+00', NULL, true, false, false, false, NULL, NULL, NULL, NULL, '2026-12-07 16:24:20.111314+00', '2026-12-07 16:24:20.111314+00', 'Susanne', 'Bach', false, NULL, true, NULL, NULL, NULL, NULL, false, NULL, NULL, NULL, false),
	(420507805709553, 'mads@theta.test', 'argon2id', '$argon2id$v=19$m=65536,t=3,p=4$UOly8NlxYdP3imuHVInXhw$AKvqpIVoox4TeXBKDaSRw2HPhZfGQqnRaxSEY8RhfqU', NULL, NULL, '2026-12-07 16:24:20.112526+00', NULL, true, false, false, false, NULL, NULL, NULL, NULL, '2026-12-07 16:24:20.112526+00', '2026-12-07 16:24:20.112526+00', 'Mads', 'Møller', false, NULL, true, NULL, NULL, NULL, NULL, false, NULL, NULL, NULL, false),
	(176515626120439, 'asta@theta.test', 'argon2id', '$argon2id$v=19$m=65536,t=3,p=4$UOly8NlxYdP3imuHVInXhw$AKvqpIVoox4TeXBKDaSRw2HPhZfGQqnRaxSEY8RhfqU', NULL, NULL, '2026-12-07 16:24:20.11368+00', NULL, true, false, false, false, NULL, NULL, NULL, NULL, '2026-12-07 16:24:20.11368+00', '2026-12-07 16:24:20.11368+00', 'Asta', 'Winther', false, NULL, true, NULL, NULL, NULL, NULL, false, NULL, NULL, NULL, false),
	(536475674240073, 'ulla@theta.test', 'argon2id', '$argon2id$v=19$m=65536,t=3,p=4$UOly8NlxYdP3imuHVInXhw$AKvqpIVoox4TeXBKDaSRw2HPhZfGQqnRaxSEY8RhfqU', NULL, NULL, '2026-12-07 16:24:20.11725+00', NULL, false, false, false, false, NULL, NULL, NULL, NULL, '2026-12-07 16:24:20.11725+00', '2026-12-07 16:24:20.11725+00', 'Ulla', 'Schmidt', false, NULL, true, NULL, NULL, NULL, NULL, false, NULL, NULL, NULL, false),
	(456634374169695, 'stig@theta.test', 'argon2id', '$argon2id$v=19$m=65536,t=3,p=4$UOly8NlxYdP3imuHVInXhw$AKvqpIVoox4TeXBKDaSRw2HPhZfGQqnRaxSEY8RhfqU', NULL, NULL, '2026-12-07 16:24:20.120718+00', NULL, true, false, false, true, NULL, NULL, NULL, NULL, '2026-12-07 16:24:20.120718+00', '2026-12-07 16:24:20.120718+00', 'Stig', 'Thomsen', false, NULL, true, NULL, NULL, NULL, NULL, false, NULL, NULL, NULL, false),
	(765794065781919, 'gorm@theta.test', 'pbkdf2_sha256', 'b652cf1c439e79f82fcba09fb18c9d0be22a710b53722b974350e31f80d0ab52', '0f1e2d3c4b5a69788796a5b4c3d2e1f0', 600000, '2026-12-07 16:24:20.122014+00', NULL, true, false, false, false, NULL, NULL, NULL, NULL, '2026-12-07 16:24:20.122014+00', '2026-12-07 16:24:20.122014+00', 'Gorm', 'Olsen', false, NULL, true, NULL, NULL, NULL, NULL, false, NULL, NULL, NULL, false),
	(972024867742770, 'mette@theta.test', 'argon2id', '$argon2id$v=19$m=65536,t=3,p=4$eVm8mu7ztWmnFsGGgSvrHQ$WEUy+SjSYTh/nwTa0agi0AAPNBrsgip1mTWsMGUImL4', NULL, NULL, '2026-12-07 16:24:16.58793+00', NULL, true, false, false, false, NULL, NULL, '2026-12-07 16:24:20.267+00', NULL, '2026-12-07 16:24:16.58793+00', '2026-12-07 16:24:20.267+00', 'Mette', 'Jensen', false, NULL, true, NULL, NULL, NULL, NULL, false, NULL, NULL, NULL, false),
	(604834873181411, 'anne@theta.test', 'argon2id', '$argon2id$v=19$m=65536,t=3,p=4$eVm8mu7ztWmnFsGGgSvrHQ$WEUy+SjSYTh/nwTa0agi0AAPNBrsgip1mTWsMGUImL4', NULL, NULL, '2026-12-07 16:24:16.743002+00', NULL, true, false, false, false, NULL, NULL, '2026-12-07 16:24:20.414+00', NULL, '2026-12-07 16:24:16.743002+00', '2026-12-07 16:24:20.414+00', 'Anne', 'Larsen', false, NULL, true, NULL, NULL, NULL, NULL, false, NULL, NULL, NULL, false),
	(504181135021108, 'karin@theta.test', 'argon2id', '$argon2id$v=19$m=65536,t=3,p=4$eVm8mu7ztWmnFsGGgSvrHQ$WEUy+SjSYTh/nwTa0agi0AAPNBrsgip1mTWsMGUImL4', NULL, NULL, '2026-12-07 16:24:16.908467+00', NULL, true, false, true, false, NULL, NULL, '2026-12-07 16:24:20.657+00', NULL, '2026-12-07 16:24:16.908467+00', '2026-12-07 16:24:20.657+00', 'Karin', 'Holm', false, NULL, true, NULL, NULL, NULL, NULL, false, NULL, NULL, NULL, false),
	(822316599399507, 'pernille@theta.test', 'argon2id', '$argon2id$v=19$m=65536,t=3,p=4$UOly8NlxYdP3imuHVInXhw$AKvqpIVoox4TeXBKDaSRw2HPhZfGQqnRaxSEY8RhfqU', NULL, NULL, '2026-12-07 16:24:20.103013+00', NULL, true, false, false, false, NULL, NULL, '2026-12-07 16:24:20.817+00', NULL, '2026-12-07 16:24:20.103013+00', '2026-12-07 16:24:20.817+00', 'Pernille', 'Friis', false, NULL, true, NULL, NULL, NULL, NULL, false, NULL, NULL, NULL, false),
	(523725720589414, 'kasper@theta.test', 'argon2id', '$argon2id$v=19$m=65536,t=3,p=4$UOly8NlxYdP3imuHVInXhw$AKvqpIVoox4TeXBKDaSRw2HPhZfGQqnRaxSEY8RhfqU', NULL, NULL, '2026-12-07 16:24:20.114825+00', NULL, true, false, false, false, '2026-11-01 00:00:00+00', '2099-01-01 00:00:00+00', NULL, NULL, '2026-12-07 16:24:20.114825+00', '2026-12-07 16:24:20.114825+00', 'Kasper', 'Juhl', false, NULL, true, NULL, NULL, NULL, NULL, false, NULL, NULL, NULL, false),
	(501980417234007, 'dorte@theta.test', 'argon2id', '$argon2id$v=19$m=65536,t=3,p=4$UOly8NlxYdP3imuHVInXhw$AKvqpIVoox4TeXBKDaSRw2HPhZfGQqnRaxSEY8RhfqU', NULL, NULL, '2026-12-07 16:24:20.116063+00', NULL, true, false, false, false, NULL, NULL, NULL, '2026-11-01 00:00:00+00', '2026-12-07 16:24:20.116063+00', '2026-12-07 16:24:20.116063+00', 'Dorte', 'Brandt', false, NULL, true, NULL, NULL, NULL, NULL, false, NULL, NULL, NULL, false),
	(263373140309187, 'emma@theta.test', 'argon2id', '$argon2id$v=19$m=65536,t=3,p=4$UOly8NlxYdP3imuHVInXhw$AKvqpIVoox4TeXBKDaSRw2HPhZfGQqnRaxSEY8RhfqU', NULL, NULL, '2026-12-07 16:24:20.118438+00', NULL, true, false, false, false, NULL, NULL, NULL, NULL, '2026-12-07 16:24:20.118438+00', '2026-12-07 16:24:20.118438+00', 'Emma', 'Clausen', false, 'en', true, NULL, NULL, NULL, NULL, false, NULL, NULL, NULL, false),
	(110750750884994, 'nuka@theta.test', 'argon2id', '$argon2id$v=19$m=65536,t=3,p=4$UOly8NlxYdP3imuHVInXhw$AKvqpIVoox4TeXBKDaSRw2HPhZfGQqnRaxSEY8RhfqU', NULL, NULL, '2026-12-07 16:24:20.119571+00', NULL, true, false, false, false, NULL, NULL, NULL, NULL, '2026-12-07 16:24:20.119571+00', '2026-12-07 16:24:20.119571+00', 'Nuka', 'Petersen', false, 'kl', true, NULL, NULL, NULL, NULL, false, NULL, NULL, NULL, false);


--
-- Data for Name: apns_voip_tokens; Type: TABLE DATA; Schema: public; Owner: -
--



--
-- Data for Name: groups; Type: TABLE DATA; Schema: public; Owner: -
--

INSERT INTO public.groups (id, name, legacy_slug, description, parent_id, privacy_level, requires_approval, application_questions, cover_image_id, moderation_mode, group_type, hidden_tabs, allow_anonymous_posts, custom_emojis_enabled, custom_emojis_who_can_add, activity_pub_enabled, base_location, fb_source_group_id, fb_member_count, deleted_at, created_at, updated_at, documents_who_can_upload, allow_public_posts, location_lat, location_lng, audience, sidebar_cards, share_posts_in_chat, share_events_in_chat, who_can_invite, system_role) VALUES
	(157898531857552, 'Begivenheder uden gruppe', NULL, NULL, NULL, 'secret_group', false, '[]', NULL, 'flag_mode', NULL, '[]', false, false, 'admins_only', false, NULL, NULL, NULL, NULL, '2026-12-07 16:24:14.058506+00', '2026-12-07 16:24:14.058506+00', 'moderators_only', false, NULL, NULL, 'open', '[]', false, false, 'admins', 'event_host'),
	(415331869799554, 'Strikkecafé i Aarhus', NULL, 'Hver tirsdag på biblioteket. Alle niveauer er velkomne — tag dit eget garn med.', NULL, 'public_group', false, '[]', NULL, 'flag_mode', NULL, '[]', false, true, 'admins_only', false, NULL, NULL, NULL, NULL, '2026-12-07 16:24:17.025827+00', '2026-12-07 16:24:17.025827+00', 'moderators_only', true, NULL, NULL, 'open', '[]', false, false, 'admins', NULL),
	(192228932138207, 'Løbeklubben Valby', NULL, 'Rolige ture i Valbyparken og rundt om Damhussøen. Vi venter på hinanden.', NULL, 'public_group', false, '[]', NULL, 'flag_mode', NULL, '[]', false, true, 'admins_only', false, NULL, NULL, NULL, NULL, '2026-12-07 16:24:17.052847+00', '2026-12-07 16:24:17.052847+00', 'moderators_only', true, NULL, NULL, 'open', '[]', false, false, 'admins', NULL),
	(223244206818538, 'Fuglekiggere på Amager', NULL, 'Ture på Vestamager og i Kalvebod Fælled. Kikkert kan lånes.', NULL, 'public_group', false, '[]', NULL, 'flag_mode', NULL, '[]', false, true, 'admins_only', false, NULL, NULL, NULL, NULL, '2026-12-07 16:24:17.119022+00', '2026-12-07 16:24:17.119022+00', 'moderators_only', true, NULL, NULL, 'open', '[]', false, false, 'admins', NULL),
	(900194175677628, 'Digitale frivillige', 'digitale-frivillige', 'Vi hjælper medlemmerne i gang med Theta. Spørgsmål og erfaringer deles her.', NULL, 'private_group', true, '[]', NULL, 'flag_mode', NULL, '[]', false, true, 'admins_only', false, NULL, NULL, NULL, NULL, '2026-12-07 16:24:17.09691+00', '2026-12-07 16:24:17.09691+00', 'moderators_only', true, NULL, NULL, 'open', '[]', false, false, 'admins', NULL),
	(472045609247864, 'Planlægning af sommerfesten', 'sommerfesten', 'Hemmelig gruppe — festen skal være en overraskelse for resten af klubben.', NULL, 'secret_group', true, '[]', NULL, 'flag_mode', NULL, '[]', false, true, 'admins_only', false, NULL, NULL, NULL, NULL, '2026-12-07 16:24:17.077287+00', '2026-12-07 16:24:17.077287+00', 'moderators_only', true, NULL, NULL, 'open', '[]', false, false, 'admins', NULL),
	(163311912076323, 'Bestyrelsen', 'bestyrelsen', 'Bestyrelsens arbejdsrum: referater, budget og beslutninger.', 586247096632357, 'private_group', true, '[]', NULL, 'flag_mode', NULL, '[]', false, true, 'admins_only', false, NULL, NULL, NULL, NULL, '2026-12-07 16:24:17.140317+00', '2026-12-07 16:24:17.140317+00', 'moderators_only', true, NULL, NULL, 'members_only', '[]', false, false, 'admins', NULL),
	(142125450200167, 'Kompostholdet', 'kompostholdet', 'Åben undergruppe: vi vender kompostbunkerne den første søndag i måneden.', 586247096632357, 'public_group', false, '[]', NULL, 'flag_mode', NULL, '["begivenheder", "medier"]', false, true, 'admins_only', false, NULL, NULL, NULL, NULL, '2026-12-07 16:24:20.303761+00', '2026-12-07 16:24:20.303761+00', 'moderators_only', true, NULL, NULL, 'open', '[]', false, false, 'admins', NULL),
	(137785707447300, 'Nøgleholdet', 'noegleholdet', 'Kun for haveklubbens medlemmer: hvem har nøglen til redskabsskuret.', 586247096632357, 'public_group', false, '[]', NULL, 'flag_mode', NULL, '[]', false, true, 'admins_only', false, NULL, NULL, NULL, NULL, '2026-12-07 16:24:20.346152+00', '2026-12-07 16:24:20.346152+00', 'moderators_only', true, NULL, NULL, 'members_only', '[]', false, false, 'admins', NULL),
	(987739227923484, 'Nedlagt forening', 'nedlagt-forening', 'Denne gruppe er nedlagt.', NULL, 'public_group', false, '[]', NULL, 'flag_mode', NULL, '[]', false, true, 'admins_only', false, NULL, NULL, NULL, '2026-11-01 00:00:00+00', '2026-12-07 16:24:20.426425+00', '2026-12-07 16:24:20.426425+00', 'moderators_only', true, NULL, NULL, 'open', '[]', false, false, 'admins', NULL),
	(586247096632357, 'Haveklubben Østerbro', 'haveklubben-oesterbro', 'Vi dyrker grøntsager, bytter stiklinger og hjælper hinanden med bedene i fælleshaven bag Sankt Kjelds Plads.', NULL, 'public_group', false, '[]', 479375954535551, 'flag_mode', NULL, '[]', false, true, 'admins_only', false, NULL, NULL, NULL, NULL, '2026-12-07 16:24:16.971312+00', '2026-12-07 16:24:16.971312+00', 'moderators_only', true, NULL, NULL, 'open', '[]', false, false, 'admins', NULL);


--
-- Data for Name: broadcasts; Type: TABLE DATA; Schema: public; Owner: -
--

INSERT INTO public.broadcasts (id, parent_group_id, author_id, title, body_raw, filters, target_count, status, created_at, updated_at) VALUES
	(865716298851370, 586247096632357, 972024867742770, 'Generalforsamling i april', 'Kære alle. Generalforsamlingen holdes i fælleshuset. Dagsordenen følger, og @[699666696811555] tager imod forslag.', '{"targetGroupIds": [163311912076323, 142125450200167, 137785707447300]}', 3, 'completed', '2026-12-07 16:24:20.967079+00', '2026-12-07 16:24:21.009+00');


--
-- Data for Name: connected_apps; Type: TABLE DATA; Schema: public; Owner: -
--



--
-- Data for Name: events; Type: TABLE DATA; Schema: public; Owner: -
--

INSERT INTO public.events (id, author_id, title, description, location, location_url, starts_at, ends_at, cover_image_id, capacity, is_private, reminded_at, cancelled_at, deleted_at, created_at, updated_at, description_html, description_blocks, is_public, open_signup, signup_group_id, faq, host_group_id, invite_only, request_question, location_lat, location_lng, location_address, series_id, series_repeat, groupless, listed) VALUES
	(375738314064962, 253696987362463, 'Fælles løbetur rundt om Damhussøen', 'Vi løber i roligt tempo, ca. 5 km. Mødested ved Damhuskroen.', 'Damhuskroen, Roskildevej 339, 2610 Rødovre', NULL, '2026-12-11 09:00:00+00', '2026-12-11 10:30:00+00', NULL, NULL, false, NULL, NULL, NULL, '2026-12-07 16:24:17.994777+00', '2026-12-07 16:24:17.994777+00', '<p>Vi løber i roligt tempo, ca. 5 km. Mødested ved Damhuskroen.</p>', '[{"type": "paragraph", "content": [{"text": "Vi løber i roligt tempo, ca. 5 km. Mødested ved Damhuskroen.", "type": "text"}]}]', false, false, NULL, '[]', NULL, false, NULL, NULL, NULL, NULL, NULL, NULL, false, false),
	(563481085654112, 604834873181411, 'Strik og kaffe', 'Vores faste tirsdagsaften. Kaffen er gratis, kagen koster 10 kr.', 'Dokk1, Hack Kampmanns Plads 2, 8000 Aarhus C', NULL, '2026-12-15 18:00:00+00', '2026-12-15 20:00:00+00', NULL, NULL, false, NULL, NULL, NULL, '2026-12-07 16:24:18.171201+00', '2026-12-07 16:24:18.171201+00', '<p>Vores faste tirsdagsaften. Kaffen er gratis, kagen koster 10 kr.</p>', '[{"type": "paragraph", "content": [{"text": "Vores faste tirsdagsaften. Kaffen er gratis, kagen koster 10 kr.", "type": "text"}]}]', false, false, NULL, '[]', NULL, false, NULL, NULL, NULL, NULL, NULL, NULL, false, false);


--
-- Data for Name: posts; Type: TABLE DATA; Schema: public; Owner: -
--

INSERT INTO public.posts (id, container_type, container_id, group_id, parent_id, author_id, body_raw, body_html, is_anonymous, title, broadcast_id, bumped_at, reply_count, pinned_at, edited_at, hidden_at, hidden_reason, deleted_at, deleted_by_id, created_at, updated_at, published_at, dismissed_link_preview_url, body_blocks, is_public, via_app_id, event_id, staff_hidden_at) VALUES
	(269942884836523, 'group', 586247096632357, 586247096632357, 796757321286687, 699666696811555, 'Jeg tager gerne æbletræerne. Har nogen en ordentlig grensaks?', '<p>Jeg tager gerne æbletræerne. Har nogen en ordentlig grensaks?</p>', false, NULL, NULL, '2026-12-07 13:54:17.387262+00', 0, NULL, NULL, NULL, NULL, NULL, NULL, '2026-12-07 13:54:17.387262+00', '2026-12-07 16:24:17.349044+00', '2026-12-07 13:54:17.387262+00', NULL, '[{"type": "paragraph", "content": [{"text": "Jeg tager gerne æbletræerne. Har nogen en ordentlig grensaks?", "type": "text"}]}]', false, NULL, NULL, NULL),
	(477488824607873, 'group', 586247096632357, 586247096632357, 269942884836523, 253696987362463, 'Jeg har en, du kan låne. Den ligger i skuret.', '<p>Jeg har en, du kan låne. Den ligger i skuret.</p>', false, NULL, NULL, '2026-12-07 14:24:17.445267+00', 0, NULL, NULL, NULL, NULL, NULL, NULL, '2026-12-07 14:24:17.445267+00', '2026-12-07 16:24:17.407938+00', '2026-12-07 14:24:17.445267+00', NULL, '[{"type": "paragraph", "content": [{"text": "Jeg har en, du kan låne. Den ligger i skuret.", "type": "text"}]}]', false, NULL, NULL, NULL),
	(801544402998330, 'group', 586247096632357, 586247096632357, 796757321286687, 604834873181411, 'Jeg kan desværre kun om søndagen, men så kommer jeg med kage 🍰', '<p>Jeg kan desværre kun om søndagen, men så kommer jeg med kage 🍰</p>', false, NULL, NULL, '2026-12-07 15:24:17.48275+00', 0, NULL, NULL, NULL, NULL, NULL, NULL, '2026-12-07 15:24:17.48275+00', '2026-12-07 16:24:17.448069+00', '2026-12-07 15:24:17.48275+00', NULL, '[{"type": "paragraph", "content": [{"text": "Jeg kan desværre kun om søndagen, men så kommer jeg med kage 🍰", "type": "text"}]}]', false, NULL, NULL, NULL),
	(796757321286687, 'group', 586247096632357, 586247096632357, NULL, 972024867742770, 'Hej alle sammen! Foråret er på vej, og bedene trænger til en kærlig hånd.

Vi mødes ved redskabsskuret og tager det i tre hold:

- Lugning af krydderurtebedet
- Beskæring af æbletræerne
- Oprydning i kompostbunkerne

Der er kaffe og kage bagefter. Stem på datoen herunder.', '<p>Hej alle sammen! Foråret er på vej, og bedene trænger til en kærlig hånd.</p>
<p>Vi mødes ved redskabsskuret og tager det i tre hold:</p>
<ul>
<li>Lugning af krydderurtebedet</li>
<li>Beskæring af æbletræerne</li>
<li>Oprydning i kompostbunkerne</li>
</ul>
<p>Der er kaffe og kage bagefter. Stem på datoen herunder.</p>', false, 'Arbejdsdag i haven', NULL, '2026-12-07 15:24:17.484161+00', 3, NULL, NULL, NULL, NULL, NULL, NULL, '2026-12-07 13:24:17.210045+00', '2026-12-07 16:24:17.160762+00', '2026-12-07 13:24:17.210045+00', NULL, '[{"type": "paragraph", "content": [{"text": "Hej alle sammen! Foråret er på vej, og bedene trænger til en kærlig hånd.", "type": "text"}]}, {"type": "paragraph", "content": [{"text": "Vi mødes ved redskabsskuret og tager det i tre hold:", "type": "text"}]}, {"type": "list", "items": [[{"type": "paragraph", "content": [{"text": "Lugning af krydderurtebedet", "type": "text"}]}], [{"type": "paragraph", "content": [{"text": "Beskæring af æbletræerne", "type": "text"}]}], [{"type": "paragraph", "content": [{"text": "Oprydning i kompostbunkerne", "type": "text"}]}]], "ordered": false}, {"type": "paragraph", "content": [{"text": "Der er kaffe og kage bagefter. Stem på datoen herunder.", "type": "text"}]}]', false, NULL, NULL, NULL),
	(817820336018587, 'group', 586247096632357, 586247096632357, 598023849841673, 972024867742770, 'Ja tak! Jeg har tre ekstra tomater af sorten Gardener''s Delight.', '<p>Ja tak! Jeg har tre ekstra tomater af sorten Gardener’s Delight.</p>', false, NULL, NULL, '2026-12-06 22:24:17.56986+00', 0, NULL, NULL, NULL, NULL, NULL, NULL, '2026-12-06 22:24:17.56986+00', '2026-12-07 16:24:17.540683+00', '2026-12-06 22:24:17.56986+00', NULL, '[{"type": "paragraph", "content": [{"text": "Ja tak! Jeg har tre ekstra tomater af sorten Gardener’s Delight.", "type": "text"}]}]', false, NULL, NULL, NULL),
	(598023849841673, 'group', 586247096632357, 586247096632357, NULL, 815535209342132, 'Nogen der vil bytte squashplanter for tomatplanter? Jeg har sået alt for mange 😅', '<p>Nogen der vil bytte squashplanter for tomatplanter? Jeg har sået alt for mange 😅</p>', false, NULL, NULL, '2026-12-06 22:24:17.571855+00', 1, NULL, NULL, NULL, NULL, NULL, NULL, '2026-12-06 20:24:17.5086+00', '2026-12-07 16:24:17.487455+00', '2026-12-06 20:24:17.5086+00', NULL, '[{"type": "paragraph", "content": [{"text": "Nogen der vil bytte squashplanter for tomatplanter? Jeg har sået alt for mange 😅", "type": "text"}]}]', false, NULL, NULL, NULL),
	(830219497436226, 'group', 163311912076323, 163311912076323, 426478196868257, 699666696811555, 'Tak for referatet. Ingen rettelser herfra.', '<p>Tak for referatet. Ingen rettelser herfra.</p>', false, NULL, NULL, '2026-12-06 12:24:17.685244+00', 0, NULL, NULL, NULL, NULL, NULL, NULL, '2026-12-06 12:24:17.685244+00', '2026-12-07 16:24:17.659582+00', '2026-12-06 12:24:17.685244+00', NULL, '[{"type": "paragraph", "content": [{"text": "Tak for referatet. Ingen rettelser herfra.", "type": "text"}]}]', false, NULL, NULL, NULL),
	(516738446071002, 'group', 223244206818538, 223244206818538, NULL, 815535209342132, 'Vi så både rørhøg og skeheje på søndagens tur. Næste tur bliver i maj — følg med her.', '<p>Vi så både rørhøg og skeheje på søndagens tur. Næste tur bliver i maj — følg med her.</p>', false, 'Tur til Kalvebod Fælled', NULL, '2026-12-03 22:24:17.990309+00', 0, NULL, NULL, NULL, NULL, NULL, NULL, '2026-12-03 22:24:17.978015+00', '2026-12-07 16:24:17.967081+00', '2026-12-03 22:24:17.978015+00', NULL, '[{"type": "paragraph", "content": [{"text": "Vi så både rørhøg og skeheje på søndagens tur. Næste tur bliver i maj — følg med her.", "type": "text"}]}]', false, NULL, NULL, NULL),
	(269781406057601, 'group', 192228932138207, 192228932138207, NULL, 253696987362463, 'Ny begivenhed: **Fælles løbetur rundt om Damhussøen**

fredag den 11. december 2026 kl. 10.00

[Se begivenheden](https://app.theta.dk/begivenheder/375738314064962)', '<p>Ny begivenhed: <strong>Fælles løbetur rundt om Damhussøen</strong></p>
<p>fredag den 11. december 2026 kl. 10.00</p>
<p><a href="https://app.theta.dk/begivenheder/375738314064962" rel="nofollow ugc noopener" target="_blank">Se begivenheden</a></p>', false, NULL, NULL, '2026-12-07 16:24:17.994777+00', 0, NULL, NULL, NULL, NULL, NULL, NULL, '2026-12-07 16:24:17.994777+00', '2026-12-07 16:24:17.994777+00', '2026-12-07 16:24:17.994777+00', NULL, '[{"type": "paragraph", "content": [{"text": "Ny begivenhed: ", "type": "text"}, {"type": "strong", "content": [{"text": "Fælles løbetur rundt om Damhussøen", "type": "text"}]}]}, {"type": "paragraph", "content": [{"text": "fredag den 11. december 2026 kl. 10.00", "type": "text"}]}, {"type": "paragraph", "content": [{"href": "https://app.theta.dk/begivenheder/375738314064962", "type": "link", "content": [{"text": "Se begivenheden", "type": "text"}]}]}]', false, NULL, 375738314064962, NULL),
	(599763312399408, 'group', 415331869799554, 415331869799554, NULL, 604834873181411, 'Ny begivenhed: **Strik og kaffe**

tirsdag den 15. december 2026 kl. 19.00

[Se begivenheden](https://app.theta.dk/begivenheder/563481085654112)', '<p>Ny begivenhed: <strong>Strik og kaffe</strong></p>
<p>tirsdag den 15. december 2026 kl. 19.00</p>
<p><a href="https://app.theta.dk/begivenheder/563481085654112" rel="nofollow ugc noopener" target="_blank">Se begivenheden</a></p>', false, NULL, NULL, '2026-12-07 16:24:18.171201+00', 0, NULL, NULL, NULL, NULL, NULL, NULL, '2026-12-07 16:24:18.171201+00', '2026-12-07 16:24:18.171201+00', '2026-12-07 16:24:18.171201+00', NULL, '[{"type": "paragraph", "content": [{"text": "Ny begivenhed: ", "type": "text"}, {"type": "strong", "content": [{"text": "Strik og kaffe", "type": "text"}]}]}, {"type": "paragraph", "content": [{"text": "tirsdag den 15. december 2026 kl. 19.00", "type": "text"}]}, {"type": "paragraph", "content": [{"href": "https://app.theta.dk/begivenheder/563481085654112", "type": "link", "content": [{"text": "Se begivenheden", "type": "text"}]}]}]', false, NULL, 563481085654112, NULL),
	(890331640390664, 'group', 586247096632357, 586247096632357, NULL, 253696987362463, 'Vi gentager succesen fra sidste år med fællesspisning i haven. Alle tager en ret med, og vi sørger for borde, bænke og lys. Skriv hvis du vil hjælpe med opstilling — @[972024867742770] har allerede sagt ja til at stå for musikken.', '<p>Vi gentager succesen fra sidste år med fællesspisning i haven. Alle tager en ret med, og vi sørger for borde, bænke og lys. Skriv hvis du vil hjælpe med opstilling — <a href="/profil/972024867742770" class="mention" data-user-id="972024867742770">@Mette Jensen</a> har allerede sagt ja til at stå for musikken.</p>', false, 'Fællesspisningsarrangementet i juni', NULL, '2026-12-04 18:24:17.638109+00', 0, '2026-12-07 16:24:20.909+00', NULL, NULL, NULL, NULL, NULL, '2026-12-04 18:24:17.599671+00', '2026-12-07 16:24:20.909+00', '2026-12-04 18:24:17.599671+00', NULL, '[{"type": "paragraph", "content": [{"text": "Vi gentager succesen fra sidste år med fællesspisning i haven. Alle tager en ret med, og vi sørger for borde, bænke og lys. Skriv hvis du vil hjælpe med opstilling — ", "type": "text"}, {"name": "Mette Jensen", "type": "mention", "userId": 972024867742770}, {"text": " har allerede sagt ja til at stå for musikken.", "type": "text"}]}]', false, NULL, NULL, NULL),
	(426478196868257, 'group', 163311912076323, 163311912076323, NULL, 972024867742770, 'Kort referat:

1. Budgettet for næste år er godkendt.
2. Vi søger kommunen om et nyt redskabsskur.
3. Næste møde er den første mandag i måneden.

Sig til, hvis I har rettelser.', '<p>Kort referat:</p>
<ol>
<li>Budgettet for næste år er godkendt.</li>
<li>Vi søger kommunen om et nyt redskabsskur.</li>
<li>Næste møde er den første mandag i måneden.</li>
</ol>
<p>Sig til, hvis I har rettelser.</p>', false, 'Referat fra bestyrelsesmødet', NULL, '2026-12-06 12:24:17.68722+00', 1, NULL, NULL, NULL, NULL, NULL, NULL, '2026-12-06 10:24:17.657211+00', '2026-12-07 16:24:17.642056+00', '2026-12-06 10:24:17.657211+00', NULL, '[{"type": "paragraph", "content": [{"text": "Kort referat:", "type": "text"}]}, {"type": "list", "items": [[{"type": "paragraph", "content": [{"text": "Budgettet for næste år er godkendt.", "type": "text"}]}], [{"type": "paragraph", "content": [{"text": "Vi søger kommunen om et nyt redskabsskur.", "type": "text"}]}], [{"type": "paragraph", "content": [{"text": "Næste møde er den første mandag i måneden.", "type": "text"}]}]], "ordered": true}, {"type": "paragraph", "content": [{"text": "Sig til, hvis I har rettelser.", "type": "text"}]}]', false, NULL, NULL, NULL),
	(375111323407613, 'group', 900194175677628, 900194175677628, NULL, 504181135021108, 'Husk: når et medlem ringer og ikke kan logge ind, så spørg først, om de har opdateret appen. Det løser problemet i ni ud af ti tilfælde.', '<p>Husk: når et medlem ringer og ikke kan logge ind, så spørg først, om de har opdateret appen. Det løser problemet i ni ud af ti tilfælde.</p>', false, NULL, NULL, '2026-12-06 14:24:17.963918+00', 0, '2026-12-07 16:24:20.946+00', NULL, NULL, NULL, NULL, NULL, '2026-12-06 14:24:17.940876+00', '2026-12-07 16:24:20.946+00', '2026-12-06 14:24:17.940876+00', NULL, '[{"type": "paragraph", "content": [{"text": "Husk: når et medlem ringer og ikke kan logge ind, så spørg først, om de har opdateret appen. Det løser problemet i ni ud af ti tilfælde.", "type": "text"}]}]', false, NULL, NULL, NULL),
	(954130797220980, 'group', 163311912076323, 163311912076323, NULL, 972024867742770, 'Kære alle. Generalforsamlingen holdes i fælleshuset. Dagsordenen følger, og @[699666696811555] tager imod forslag.', '<p>Kære alle. Generalforsamlingen holdes i fælleshuset. Dagsordenen følger, og <a href="/profil/699666696811555" class="mention" data-user-id="699666696811555">@Jens Nielsen</a> tager imod forslag.</p>', false, 'Generalforsamling i april', 865716298851370, '2026-12-07 16:24:20.976787+00', 0, NULL, NULL, NULL, NULL, NULL, NULL, '2026-12-07 16:24:20.976787+00', '2026-12-07 16:24:20.976787+00', '2026-12-07 16:24:20.976787+00', NULL, '[{"type": "paragraph", "content": [{"text": "Kære alle. Generalforsamlingen holdes i fælleshuset. Dagsordenen følger, og ", "type": "text"}, {"name": "Jens Nielsen", "type": "mention", "userId": 699666696811555}, {"text": " tager imod forslag.", "type": "text"}]}]', false, NULL, NULL, NULL),
	(645726470894770, 'group', 415331869799554, 415331869799554, 420193304831069, 504181135021108, 'Tak! Den tog kun tre aftener 🧶', '<p>Tak! Den tog kun tre aftener 🧶</p>', false, NULL, NULL, '2026-12-07 09:24:17.752632+00', 0, NULL, NULL, NULL, NULL, NULL, NULL, '2026-12-07 09:24:17.752632+00', '2026-12-07 16:24:17.730585+00', '2026-12-07 09:24:17.752632+00', NULL, '[{"type": "paragraph", "content": [{"text": "Tak! Den tog kun tre aftener 🧶", "type": "text"}]}]', false, NULL, NULL, NULL),
	(679137651172514, 'group', 415331869799554, 415331869799554, 420193304831069, 972024867742770, 'Den er så fin. Jeg vil gerne have en kopi af mønsteret.', '<p>Den er så fin. Jeg vil gerne have en kopi af mønsteret.</p>', false, NULL, NULL, '2026-12-07 10:24:17.776557+00', 0, NULL, NULL, NULL, NULL, NULL, NULL, '2026-12-07 10:24:17.776557+00', '2026-12-07 16:24:17.755221+00', '2026-12-07 10:24:17.776557+00', NULL, '[{"type": "paragraph", "content": [{"text": "Den er så fin. Jeg vil gerne have en kopi af mønsteret.", "type": "text"}]}]', false, NULL, NULL, NULL),
	(420193304831069, 'group', 415331869799554, 415331869799554, NULL, 604834873181411, 'Se lige den hue, Karin strikkede færdig i går! Mønsteret hedder "Bølgen" og er gratis — jeg tager en udskrift med på tirsdag.', '<p>Se lige den hue, Karin strikkede færdig i går! Mønsteret hedder “Bølgen” og er gratis — jeg tager en udskrift med på tirsdag.</p>', false, NULL, NULL, '2026-12-07 10:24:17.777853+00', 2, NULL, NULL, NULL, NULL, NULL, NULL, '2026-12-07 08:24:17.706427+00', '2026-12-07 16:24:17.690575+00', '2026-12-07 08:24:17.706427+00', NULL, '[{"type": "paragraph", "content": [{"text": "Se lige den hue, Karin strikkede færdig i går! Mønsteret hedder “Bølgen” og er gratis — jeg tager en udskrift med på tirsdag.", "type": "text"}]}]', false, NULL, NULL, NULL),
	(402594665686242, 'group', 415331869799554, 415331869799554, 777321523459297, 604834873181411, 'Det viser jeg dig gerne på tirsdag. Tricket er at tage maskerne et halvt led inde.', '<p>Det viser jeg dig gerne på tirsdag. Tricket er at tage maskerne et halvt led inde.</p>', false, NULL, NULL, '2026-12-05 16:24:17.816404+00', 0, NULL, NULL, NULL, NULL, NULL, NULL, '2026-12-05 16:24:17.816404+00', '2026-12-07 16:24:17.800927+00', '2026-12-05 16:24:17.816404+00', NULL, '[{"type": "paragraph", "content": [{"text": "Det viser jeg dig gerne på tirsdag. Tricket er at tage maskerne et halvt led inde.", "type": "text"}]}]', false, NULL, NULL, NULL),
	(777321523459297, 'group', 415331869799554, 415331869799554, NULL, 972024867742770, 'Er der nogen, der kan hjælpe mig med at samle masker op langs kanten? Jeg får altid huller.', '<p>Er der nogen, der kan hjælpe mig med at samle masker op langs kanten? Jeg får altid huller.</p>', false, NULL, NULL, '2026-12-05 16:24:17.817793+00', 1, NULL, NULL, NULL, NULL, NULL, NULL, '2026-12-05 14:24:17.798577+00', '2026-12-07 16:24:17.781202+00', '2026-12-05 14:24:17.798577+00', NULL, '[{"type": "paragraph", "content": [{"text": "Er der nogen, der kan hjælpe mig med at samle masker op langs kanten? Jeg får altid huller.", "type": "text"}]}]', false, NULL, NULL, NULL),
	(351627928048832, 'group', 192228932138207, 192228932138207, 156449115132943, 699666696811555, 'Mine sko er stadig ikke tørre 😄', '<p>Mine sko er stadig ikke tørre 😄</p>', false, NULL, NULL, '2026-12-07 05:24:17.884618+00', 0, NULL, NULL, NULL, NULL, NULL, NULL, '2026-12-07 05:24:17.884618+00', '2026-12-07 16:24:17.868299+00', '2026-12-07 05:24:17.884618+00', NULL, '[{"type": "paragraph", "content": [{"text": "Mine sko er stadig ikke tørre 😄", "type": "text"}]}]', false, NULL, NULL, NULL),
	(156449115132943, 'group', 192228932138207, 192228932138207, NULL, 253696987362463, 'Godt løbet i morges, alle sammen! 7 km i regnvejr — I er seje. 💪', '<p>Godt løbet i morges, alle sammen! 7 km i regnvejr — I er seje. 💪</p>', false, NULL, NULL, '2026-12-07 05:24:17.886123+00', 1, NULL, NULL, NULL, NULL, NULL, NULL, '2026-12-07 04:24:17.832104+00', '2026-12-07 16:24:17.820986+00', '2026-12-07 04:24:17.832104+00', NULL, '[{"type": "paragraph", "content": [{"text": "Godt løbet i morges, alle sammen! 7 km i regnvejr — I er seje. 💪", "type": "text"}]}]', false, NULL, NULL, NULL),
	(142503791477855, 'group', 472045609247864, 472045609247864, 155264517321895, 972024867742770, 'Jeg tager pynten og laver en playliste.', '<p>Jeg tager pynten og laver en playliste.</p>', false, NULL, NULL, '2026-12-06 01:24:17.921855+00', 0, NULL, NULL, NULL, NULL, NULL, NULL, '2026-12-06 01:24:17.921855+00', '2026-12-07 16:24:17.902622+00', '2026-12-06 01:24:17.921855+00', NULL, '[{"type": "paragraph", "content": [{"text": "Jeg tager pynten og laver en playliste.", "type": "text"}]}]', false, NULL, NULL, NULL),
	(155264517321895, 'group', 472045609247864, 472045609247864, NULL, 504181135021108, 'Vi skal finde ud af telt, mad og pynt. Skriv i kommentarerne, hvad du kan tage dig af.', '<p>Vi skal finde ud af telt, mad og pynt. Skriv i kommentarerne, hvad du kan tage dig af.</p>', false, 'Hvem tager sig af hvad?', NULL, '2026-12-06 01:24:17.92324+00', 1, NULL, NULL, NULL, NULL, NULL, NULL, '2026-12-06 00:24:17.900299+00', '2026-12-07 16:24:17.889365+00', '2026-12-06 00:24:17.900299+00', NULL, '[{"type": "paragraph", "content": [{"text": "Vi skal finde ud af telt, mad og pynt. Skriv i kommentarerne, hvad du kan tage dig af.", "type": "text"}]}]', false, NULL, NULL, NULL),
	(152103472575721, 'group', 142125450200167, 142125450200167, NULL, 972024867742770, 'Kære alle. Generalforsamlingen holdes i fælleshuset. Dagsordenen følger, og @[699666696811555] tager imod forslag.', '<p>Kære alle. Generalforsamlingen holdes i fælleshuset. Dagsordenen følger, og <a href="/profil/699666696811555" class="mention" data-user-id="699666696811555">@Jens Nielsen</a> tager imod forslag.</p>', false, 'Generalforsamling i april', 865716298851370, '2026-12-07 16:24:20.976787+00', 0, NULL, NULL, NULL, NULL, NULL, NULL, '2026-12-07 16:24:20.976787+00', '2026-12-07 16:24:20.976787+00', '2026-12-07 16:24:20.976787+00', NULL, '[{"type": "paragraph", "content": [{"text": "Kære alle. Generalforsamlingen holdes i fælleshuset. Dagsordenen følger, og ", "type": "text"}, {"name": "Jens Nielsen", "type": "mention", "userId": 699666696811555}, {"text": " tager imod forslag.", "type": "text"}]}]', false, NULL, NULL, NULL),
	(971596201587884, 'group', 137785707447300, 137785707447300, NULL, 972024867742770, 'Kære alle. Generalforsamlingen holdes i fælleshuset. Dagsordenen følger, og @[699666696811555] tager imod forslag.', '<p>Kære alle. Generalforsamlingen holdes i fælleshuset. Dagsordenen følger, og <a href="/profil/699666696811555" class="mention" data-user-id="699666696811555">@Jens Nielsen</a> tager imod forslag.</p>', false, 'Generalforsamling i april', 865716298851370, '2026-12-07 16:24:20.976787+00', 0, NULL, NULL, NULL, NULL, NULL, NULL, '2026-12-07 16:24:20.976787+00', '2026-12-07 16:24:20.976787+00', '2026-12-07 16:24:20.976787+00', NULL, '[{"type": "paragraph", "content": [{"text": "Kære alle. Generalforsamlingen holdes i fælleshuset. Dagsordenen følger, og ", "type": "text"}, {"name": "Jens Nielsen", "type": "mention", "userId": 699666696811555}, {"text": " tager imod forslag.", "type": "text"}]}]', false, NULL, NULL, NULL);


--
-- Data for Name: app_cards; Type: TABLE DATA; Schema: public; Owner: -
--



--
-- Data for Name: app_posts; Type: TABLE DATA; Schema: public; Owner: -
--



--
-- Data for Name: bookmarks; Type: TABLE DATA; Schema: public; Owner: -
--



--
-- Data for Name: conversations; Type: TABLE DATA; Schema: public; Owner: -
--

INSERT INTO public.conversations (id, created_by_id, last_message_at, message_count, created_at, updated_at, name, dek_wrapped, group_id, is_group) VALUES
	(733156448707822, 699666696811555, '2026-12-07 16:24:18.354443+00', 3, '2026-12-07 16:24:18.283148+00', '2026-12-07 16:24:18.36+00', NULL, 'local:v1:SVTjhDOn-wr_Zg5muqX4oSJaMRgX6K6QxncWgIXIq-fs0SIE5GFtdo3mCt3Tfw4SLS0O8rRlNUV6PXdA', NULL, false),
	(870885599147249, 504181135021108, '2026-12-07 16:24:18.424692+00', 2, '2026-12-07 16:24:18.375669+00', '2026-12-07 16:24:18.429+00', NULL, 'local:v1:N5-CgomRAMHIs50jfbqC4f2FR4aiC0wW8HyAwK5wL7RYzLA1cx8hcXBqyzCo65m857VRY0F5lkucoKJY', NULL, true);


--
-- Data for Name: calls; Type: TABLE DATA; Schema: public; Owner: -
--



--
-- Data for Name: call_participants; Type: TABLE DATA; Schema: public; Owner: -
--



--
-- Data for Name: connected_app_consents; Type: TABLE DATA; Schema: public; Owner: -
--



--
-- Data for Name: connected_app_groups; Type: TABLE DATA; Schema: public; Owner: -
--



--
-- Data for Name: content_reports; Type: TABLE DATA; Schema: public; Owner: -
--



--
-- Data for Name: conversation_invite_links; Type: TABLE DATA; Schema: public; Owner: -
--



--
-- Data for Name: conversation_invite_link_joins; Type: TABLE DATA; Schema: public; Owner: -
--



--
-- Data for Name: messenger_imports; Type: TABLE DATA; Schema: public; Owner: -
--



--
-- Data for Name: messages; Type: TABLE DATA; Schema: public; Owner: -
--

INSERT INTO public.messages (id, conversation_id, seq, author_id, kind, action_code, body_raw, body_html, reply_to_message_id, edited_at, deleted_at, created_at, updated_at, published_at, action_text, body_blocks, import_id, imported_author_name, post_id, shared_by_id, call_id) VALUES
	(184997585829600, 733156448707822, 1, 699666696811555, 'regular', NULL, 'dm1.w1mlii_Uv8sC5LO7DKeqQwnwzQjsoMOW0F7lxHICiZcCQQ3A_VCYkZAZayRF1vXJDyK7JHd1ueoMNa4PDlIYmXTrPPj2pjyk_w49_g_uS2eIlp0', 'dm1.GlwD4byq3TON5tjRevW7jj90UupJOz22NjrlF4hMSso9lld3qwRVasnWBMpmwjW0rLTw-SWTooKipm5xD1eyRBXN371cNqnsUK9Zf9oazXxOhWprIti3WiU8', NULL, NULL, NULL, '2026-12-07 16:24:18.283148+00', '2026-12-07 16:24:18.283148+00', '2026-12-07 16:24:18.283148+00', NULL, '{"enc": "dm1.Vc20ZZTvvNydnGD7_z0Wo4-twh0-U19fQbMsI1vSnihv9Qn1rsnmgtAMQY69W0w0n9sSBHM2Afmxbnwk1bTpTzUHn2d4ACK9i9VjrnMBAi_wN7zCwiK3gzwIfTKN5gBT9zg9Kk-kvYnKEM_QX_ux3iZWpvVLhI28V3z0kcG1rvAN_tml94iqKADD4PVBDdI"}', NULL, NULL, NULL, NULL, NULL),
	(184997585833701, 733156448707822, 2, 972024867742770, 'regular', NULL, 'dm1.YpZdSuZN00e-SiCwD9JxaR65eRsmExQzi38ymiYIcSpw-txikS5BT-6-_FqU69--RqxnaTteOfpXKOauIkuSmncNcCxtylWl66abqNNqs-sy', 'dm1.9Z3NoaS7_i8_Odr9khm1gXOaMD_JH86qUmB4aQs0CabPvV42K5rwbqyt7gWBlVPI0irYfIbYL2k_k2xBTBr6gDeE5j7hTrA0Pb_U5Qo4-b72FZV22-C1oQ', NULL, NULL, NULL, '2026-12-07 16:24:18.330628+00', '2026-12-07 16:24:18.330628+00', '2026-12-07 16:24:18.330628+00', NULL, '{"enc": "dm1.YH6YKulVTSStjZAH7iV_5K2Zgp6Xpf0j1Y1zEum1a2ONyIblcdeTF7EX6W-_8xvZfe7HJRW0Umfp2LZdxX57SDdftss3hrok436dZGfCHiU5tnNqRDe8fU1di98cCr-CX7r5STITGYsCmfveia-l9UpoEiqaauxWEB3eaEkKFQmCm8HnNFWQE7yPK7wA"}', NULL, NULL, NULL, NULL, NULL),
	(184997585836102, 733156448707822, 3, 699666696811555, 'regular', NULL, 'dm1.CCR2DTKHRLJXVqZiwUnw3ImW8Drujnv9sxszOrZW4fM53naIVilsE6lRc81fUZN58yXIKyKEOqE0D90WYWwrOhfbyeWGnw', 'dm1.algqWaj25vKdgdvO5W75nX4anY_mcmHd3AiLUUgJEyn5NcwNU4_5TieJj80zOiCizie2gRLTa8bSD_FJhGwyRWb33BFmNDNktgZpHgI', NULL, NULL, NULL, '2026-12-07 16:24:18.354443+00', '2026-12-07 16:24:18.354443+00', '2026-12-07 16:24:18.354443+00', NULL, '{"enc": "dm1.RyJbznTY1jTvs0U7o03Rn0B7rUJLvhduQ4-4-tFWzsXt62N1pC8Js1qvEyCQ12i8RJIw-F9xQw8L7_1PZTxHKUtwCTgpZtJY2wJCCpam4XNgiuLlFXUDUuAL33RxPPbKzfRHMIpNJElRbz_qLxxfxLZyQjiPYJgld1NB_XrcrFPwpw"}', NULL, NULL, NULL, NULL, NULL),
	(184997585838803, 870885599147249, 1, 504181135021108, 'regular', NULL, 'dm1.mq_g0sm-bxZY-VO4wkJBwhH3BnJEOZ9Bg_-fYvj8O4gALd65xz0dQrSBV_BHm4Bx-Fa4v4b3zEEH3PqyR8JVQKOWqxz_IlmnTqnQijkZMAvRSt2DtF2cFnKjHao71pSzi8k5fA', 'dm1.dxsGIJx9TYnBtxDWGOL9sh-HFGsVeiPJsthAGFMdTRiCCBzvq3cf3UzR4XGxdFl1QgboY3dBnwzg5INuzy_1WzBzxbRzwt0AUVArlZivzEXGxEY43JaL7311JrpOD-2EJgHWWa3FLYAIGWY', NULL, NULL, NULL, '2026-12-07 16:24:18.375669+00', '2026-12-07 16:24:18.375669+00', '2026-12-07 16:24:18.375669+00', NULL, '{"enc": "dm1.KrJef9ddcrqHsC81x8QlaBr_x9V4iRAFCPECpyEHTnle22V15Ul-hnv_sBewy2tcx8FxD6v-RSUaMB04xQl7LyjGz_d__XJFUMzATZhKdkN6tFQ7QvQpWXDSTbkM-V2E0BQRg3kR9U1zK1psTnMJooeS7n2lBiwUbgSTOqpz7gZ95CB-6LfmnduqtmMdPjTA4SDK9n2vbk-2s0zlTeDpgg"}', NULL, NULL, NULL, NULL, NULL),
	(184997585842904, 870885599147249, 2, 815535209342132, 'regular', NULL, 'dm1.A-wIym_nQUhtpDpePFFgu-Qec6ONEM5ROqnigOCUmOgRWnyj0lKOhqMnGQ', 'dm1.YDstPgFI7y_VHO__8qPX6-tMf18Ge_ILJvdutDwhCsBmrz0rDOMAZY0VOH3BtQMI2aY', NULL, NULL, NULL, '2026-12-07 16:24:18.424692+00', '2026-12-07 16:24:18.424692+00', '2026-12-07 16:24:18.424692+00', NULL, '{"enc": "dm1.swBEkiZu46OJr-XBIrPoNACJ5BowGcvNZIWa82VGteR7nti2BOiXfGaS83USo0gRPHliYoZfy-6s1U1Fk6RvoO0oyRJJhT6coggBPN63VjbXcn3KDDvxk0sGwNszCdRq-zw89Ojy0w"}', NULL, NULL, NULL, NULL, NULL);


--
-- Data for Name: conversation_participants; Type: TABLE DATA; Schema: public; Owner: -
--

INSERT INTO public.conversation_participants (id, conversation_id, user_id, state, state_changed_at, last_read_message_id, muted, left_at, created_at, updated_at, has_unseen_activity, post_card_push, added_by_id, muted_until, removed_at) VALUES
	(2, 733156448707822, 972024867742770, 'accepted', '2026-12-07 16:24:18.321+00', 184997585833701, false, NULL, '2026-12-07 16:24:18.283148+00', '2026-12-07 16:24:18.338+00', false, true, 699666696811555, NULL, NULL),
	(1, 733156448707822, 699666696811555, 'accepted', '2026-12-07 16:24:18.291+00', 184997585836102, false, NULL, '2026-12-07 16:24:18.283148+00', '2026-12-07 16:24:18.361+00', false, true, NULL, NULL, NULL),
	(3, 870885599147249, 504181135021108, 'accepted', '2026-12-07 16:24:18.385+00', 184997585838803, false, NULL, '2026-12-07 16:24:18.375669+00', '2026-12-07 16:24:18.388+00', false, true, NULL, NULL, NULL),
	(4, 870885599147249, 972024867742770, 'accepted', '2026-12-07 16:24:18.406+00', NULL, false, NULL, '2026-12-07 16:24:18.375669+00', '2026-12-07 16:24:18.406+00', false, true, 504181135021108, NULL, NULL),
	(5, 870885599147249, 815535209342132, 'accepted', '2026-12-07 16:24:18.415+00', 184997585842904, false, NULL, '2026-12-07 16:24:18.375669+00', '2026-12-07 16:24:18.43+00', false, true, 504181135021108, NULL, NULL);


--
-- Data for Name: custom_emojis; Type: TABLE DATA; Schema: public; Owner: -
--

INSERT INTO public.custom_emojis (id, group_id, created_by_id, shortcode, upload_id, created_at, updated_at) VALUES
	(865855964021783, 586247096632357, 972024867742770, 'gulerod', 283347104875651, '2026-12-07 16:24:21.101023+00', '2026-12-07 16:24:21.101023+00'),
	(629434593182929, 586247096632357, 972024867742770, 'vandkande', 471455966119117, '2026-12-07 16:24:21.104599+00', '2026-12-07 16:24:21.104599+00'),
	(474124911182861, 900194175677628, 504181135021108, 'gulerod', 973170833372261, '2026-12-07 16:24:21.106792+00', '2026-12-07 16:24:21.106792+00'),
	(728828044539074, 472045609247864, 504181135021108, 'gulerod', 629991902385337, '2026-12-07 16:24:21.109044+00', '2026-12-07 16:24:21.109044+00');


--
-- Data for Name: data_exports; Type: TABLE DATA; Schema: public; Owner: -
--



--
-- Data for Name: dm_blocks; Type: TABLE DATA; Schema: public; Owner: -
--



--
-- Data for Name: dm_reports; Type: TABLE DATA; Schema: public; Owner: -
--



--
-- Data for Name: document_folders; Type: TABLE DATA; Schema: public; Owner: -
--

INSERT INTO public.document_folders (id, group_id, name, created_by_id, created_at, updated_at) VALUES
	(621390897583294, 586247096632357, 'Referater', NULL, '2026-12-07 16:24:21.254135+00', '2026-12-07 16:24:21.254135+00'),
	(323440375419970, 586247096632357, 'billeder', NULL, '2026-12-07 16:24:21.254135+00', '2026-12-07 16:24:21.254135+00'),
	(270112873940000, 586247096632357, 'Åbent hus', NULL, '2026-12-07 16:24:21.254135+00', '2026-12-07 16:24:21.254135+00'),
	(865625540830314, 900194175677628, 'Vagtplaner', NULL, '2026-12-07 16:24:21.254135+00', '2026-12-07 16:24:21.254135+00'),
	(688938176492785, 900194175677628, 'Kontrakter', NULL, '2026-12-07 16:24:21.254135+00', '2026-12-07 16:24:21.254135+00'),
	(978239976141924, 472045609247864, 'Budget', NULL, '2026-12-07 16:24:21.254135+00', '2026-12-07 16:24:21.254135+00'),
	(951874314724571, 163311912076323, 'Fortroligt', NULL, '2026-12-07 16:24:21.254135+00', '2026-12-07 16:24:21.254135+00'),
	(821533208003793, 142125450200167, 'Vendeplan', NULL, '2026-12-07 16:24:21.254135+00', '2026-12-07 16:24:21.254135+00'),
	(937000914089064, 137785707447300, 'Nøgleliste', NULL, '2026-12-07 16:24:21.254135+00', '2026-12-07 16:24:21.254135+00'),
	(685641421194445, 987739227923484, 'Arkiv', NULL, '2026-12-07 16:24:21.254135+00', '2026-12-07 16:24:21.254135+00');


--
-- Data for Name: documents; Type: TABLE DATA; Schema: public; Owner: -
--

INSERT INTO public.documents (id, group_id, upload_id, uploaded_by_id, title, description, folder, created_at, updated_at, folder_id) VALUES
	(327364329890921, 586247096632357, 177673465885888, NULL, 'replay-referater-1.pdf', NULL, 'Referater', '2026-12-07 16:24:21.254135+00', '2026-12-07 16:24:21.254135+00', 621390897583294),
	(431995862398084, 586247096632357, 596527353660514, NULL, 'replay-referater-2.pdf', NULL, 'Referater', '2026-12-07 16:24:21.254135+00', '2026-12-07 16:24:21.254135+00', 621390897583294),
	(838168312648820, 900194175677628, 489517085238377, NULL, 'replay-vagtplaner-1.pdf', NULL, 'Vagtplaner', '2026-12-07 16:24:21.254135+00', '2026-12-07 16:24:21.254135+00', 865625540830314),
	(975562104530155, 472045609247864, 443447308829801, NULL, 'replay-budget-1.pdf', NULL, 'Budget', '2026-12-07 16:24:21.254135+00', '2026-12-07 16:24:21.254135+00', 978239976141924),
	(438188824044732, 163311912076323, 966410769028342, NULL, 'replay-fortroligt-1.pdf', NULL, 'Fortroligt', '2026-12-07 16:24:21.254135+00', '2026-12-07 16:24:21.254135+00', 951874314724571),
	(291888652964980, 137785707447300, 406423929431225, NULL, 'replay-nøgleliste-1.pdf', NULL, 'Nøgleliste', '2026-12-07 16:24:21.254135+00', '2026-12-07 16:24:21.254135+00', 937000914089064);


--
-- Data for Name: effective_memberships; Type: TABLE DATA; Schema: public; Owner: -
--

INSERT INTO public.effective_memberships (user_id, group_id, status, direct_role, is_direct, is_inherited, role, effective_role, is_content_visible) VALUES
	(972024867742770, 586247096632357, 'active', 'admin', true, false, 'admin', 'admin', true),
	(699666696811555, 586247096632357, 'active', 'member', true, false, 'member', 'member', true),
	(604834873181411, 586247096632357, 'active', 'member', true, false, 'member', 'member', true),
	(253696987362463, 586247096632357, 'active', 'member', true, false, 'member', 'member', true),
	(815535209342132, 586247096632357, 'active', 'member', true, false, 'member', 'member', true),
	(604834873181411, 415331869799554, 'active', 'admin', true, false, 'admin', 'admin', true),
	(972024867742770, 415331869799554, 'active', 'member', true, false, 'member', 'member', true),
	(504181135021108, 415331869799554, 'active', 'member', true, false, 'member', 'member', true),
	(253696987362463, 192228932138207, 'active', 'admin', true, false, 'admin', 'admin', true),
	(972024867742770, 192228932138207, 'active', 'member', true, false, 'member', 'member', true),
	(699666696811555, 192228932138207, 'active', 'member', true, false, 'member', 'member', true),
	(815535209342132, 192228932138207, 'active', 'member', true, false, 'member', 'member', true),
	(504181135021108, 472045609247864, 'active', 'admin', true, false, 'admin', 'admin', true),
	(972024867742770, 472045609247864, 'active', 'member', true, false, 'member', 'member', true),
	(504181135021108, 900194175677628, 'active', 'admin', true, false, 'admin', 'admin', true),
	(972024867742770, 900194175677628, 'active', 'member', true, false, 'member', 'member', true),
	(815535209342132, 900194175677628, 'active', 'member', true, false, 'member', 'member', true),
	(815535209342132, 223244206818538, 'active', 'admin', true, false, 'admin', 'admin', true),
	(253696987362463, 223244206818538, 'active', 'member', true, false, 'member', 'member', true),
	(972024867742770, 163311912076323, 'active', 'admin', true, true, 'admin', 'admin', true),
	(699666696811555, 163311912076323, 'active', 'member', true, false, 'member', 'member', true),
	(972024867742770, 142125450200167, 'active', 'admin', true, true, 'admin', 'admin', true),
	(972024867742770, 137785707447300, 'active', 'admin', true, true, 'admin', 'admin', true),
	(604834873181411, 987739227923484, 'active', 'admin', true, false, 'admin', 'admin', true),
	(375119256474759, 586247096632357, 'active', 'member', true, false, 'member', 'member', true),
	(523725720589414, 586247096632357, 'active', 'member', true, false, 'member', 'member', true),
	(501980417234007, 586247096632357, 'active', 'member', true, false, 'member', 'member', true),
	(536475674240073, 586247096632357, 'active', 'member', true, false, 'member', 'member', true),
	(263373140309187, 586247096632357, 'active', 'member', true, false, 'member', 'member', true),
	(110750750884994, 586247096632357, 'active', 'member', true, false, 'member', 'member', true),
	(765794065781919, 586247096632357, 'active', 'member', true, false, 'member', 'member', true),
	(375119256474759, 900194175677628, 'active', 'member', true, false, 'member', 'member', true),
	(523725720589414, 900194175677628, 'active', 'member', true, false, 'member', 'member', true),
	(501980417234007, 900194175677628, 'active', 'member', true, false, 'member', 'member', true),
	(536475674240073, 900194175677628, 'active', 'member', true, false, 'member', 'member', true),
	(375119256474759, 472045609247864, 'active', 'member', true, false, 'member', 'member', true),
	(604834873181411, 142125450200167, 'active', 'member', true, false, 'member', 'member', true),
	(699666696811555, 137785707447300, 'active', 'member', true, false, 'member', 'member', true),
	(420507805709553, 586247096632357, 'active', 'moderator', true, false, 'moderator', 'moderator', true),
	(590508673303711, 586247096632357, 'banned', 'member', true, false, 'member', NULL, false),
	(126825772090483, 586247096632357, 'expelled', 'member', true, false, 'member', NULL, false),
	(586989810046142, 586247096632357, 'invited', 'member', true, false, 'member', NULL, false),
	(420507805709553, 900194175677628, 'active', 'moderator', true, false, 'moderator', 'moderator', true),
	(590508673303711, 900194175677628, 'banned', 'member', true, false, 'member', NULL, false),
	(126825772090483, 900194175677628, 'expelled', 'member', true, false, 'member', NULL, false),
	(586989810046142, 900194175677628, 'invited', 'member', true, false, 'member', NULL, false),
	(420507805709553, 472045609247864, 'active', 'moderator', true, false, 'moderator', 'moderator', true),
	(590508673303711, 472045609247864, 'banned', 'member', true, false, 'member', NULL, false),
	(126825772090483, 472045609247864, 'expelled', 'member', true, false, 'member', NULL, false),
	(586989810046142, 472045609247864, 'invited', 'member', true, false, 'member', NULL, false),
	(822316599399507, 900194175677628, 'pending', 'member', true, false, 'member', NULL, false),
	(822316599399507, 472045609247864, 'pending', 'member', true, false, 'member', NULL, false),
	(176515626120439, 586247096632357, 'active', 'admin', true, false, 'admin', 'admin', true),
	(176515626120439, 137785707447300, 'active', NULL, false, true, 'admin', 'admin', true),
	(176515626120439, 142125450200167, 'active', NULL, false, true, 'admin', 'admin', true),
	(176515626120439, 163311912076323, 'active', NULL, false, true, 'admin', 'admin', true);


--
-- Data for Name: email_tokens; Type: TABLE DATA; Schema: public; Owner: -
--



--
-- Data for Name: event_editors; Type: TABLE DATA; Schema: public; Owner: -
--



--
-- Data for Name: event_groups; Type: TABLE DATA; Schema: public; Owner: -
--

INSERT INTO public.event_groups (event_id, group_id, created_at) VALUES
	(375738314064962, 192228932138207, '2026-12-07 16:24:17.994777+00'),
	(563481085654112, 415331869799554, '2026-12-07 16:24:18.171201+00');


--
-- Data for Name: event_invitees; Type: TABLE DATA; Schema: public; Owner: -
--



--
-- Data for Name: event_mutes; Type: TABLE DATA; Schema: public; Owner: -
--



--
-- Data for Name: event_removals; Type: TABLE DATA; Schema: public; Owner: -
--



--
-- Data for Name: event_rsvps; Type: TABLE DATA; Schema: public; Owner: -
--

INSERT INTO public.event_rsvps (id, event_id, user_id, status, created_at, updated_at, request_note, response_message, decided_by_id, decided_at, join_group_id) VALUES
	(1, 375738314064962, 972024867742770, 'going', '2026-12-07 16:24:18.058587+00', '2026-12-07 16:24:18.058587+00', NULL, NULL, NULL, NULL, NULL),
	(2, 375738314064962, 699666696811555, 'interested', '2026-12-07 16:24:18.099426+00', '2026-12-07 16:24:18.099426+00', NULL, NULL, NULL, NULL, NULL),
	(3, 375738314064962, 815535209342132, 'going', '2026-12-07 16:24:18.129348+00', '2026-12-07 16:24:18.129348+00', NULL, NULL, NULL, NULL, NULL),
	(4, 563481085654112, 972024867742770, 'going', '2026-12-07 16:24:18.215943+00', '2026-12-07 16:24:18.215943+00', NULL, NULL, NULL, NULL, NULL),
	(5, 563481085654112, 504181135021108, 'going', '2026-12-07 16:24:18.252464+00', '2026-12-07 16:24:18.252464+00', NULL, NULL, NULL, NULL, NULL);


--
-- Data for Name: expo_push_subscriptions; Type: TABLE DATA; Schema: public; Owner: -
--



--
-- Data for Name: feedbacks; Type: TABLE DATA; Schema: public; Owner: -
--



--
-- Data for Name: feedback_replies; Type: TABLE DATA; Schema: public; Owner: -
--



--
-- Data for Name: feedback_uploads; Type: TABLE DATA; Schema: public; Owner: -
--



--
-- Data for Name: group_bot_traces; Type: TABLE DATA; Schema: public; Owner: -
--



--
-- Data for Name: group_bots; Type: TABLE DATA; Schema: public; Owner: -
--



--
-- Data for Name: group_creation_requests; Type: TABLE DATA; Schema: public; Owner: -
--



--
-- Data for Name: group_features; Type: TABLE DATA; Schema: public; Owner: -
--



--
-- Data for Name: group_feed_versions; Type: TABLE DATA; Schema: public; Owner: -
--

INSERT INTO public.group_feed_versions (group_id, version, poll_closes) VALUES
	(223244206818538, 8, '{}'),
	(192228932138207, 21, '{}'),
	(415331869799554, 40, '{}'),
	(900194175677628, 13, '{}'),
	(472045609247864, 16, '{}'),
	(163311912076323, 17, '{}'),
	(142125450200167, 3, '{}'),
	(137785707447300, 3, '{}'),
	(987739227923484, 4, '{}'),
	(586247096632357, 66, '{}');


--
-- Data for Name: group_follows; Type: TABLE DATA; Schema: public; Owner: -
--



--
-- Data for Name: group_invite_links; Type: TABLE DATA; Schema: public; Owner: -
--



--
-- Data for Name: group_invite_link_joins; Type: TABLE DATA; Schema: public; Owner: -
--



--
-- Data for Name: group_notification_overrides; Type: TABLE DATA; Schema: public; Owner: -
--



--
-- Data for Name: group_ranks; Type: TABLE DATA; Schema: public; Owner: -
--



--
-- Data for Name: group_reports; Type: TABLE DATA; Schema: public; Owner: -
--



--
-- Data for Name: group_rules; Type: TABLE DATA; Schema: public; Owner: -
--

INSERT INTO public.group_rules (id, group_id, "position", title, body, created_at, updated_at) VALUES
	(424627292136498, 586247096632357, 1, 'Tal pænt til hinanden', 'Vi er naboer. Uenighed er fint; personangreb er ikke.', '2026-12-07 16:24:20.85557+00', '2026-12-07 16:24:20.85557+00'),
	(658072372831287, 586247096632357, 2, 'Ingen reklamer', NULL, '2026-12-07 16:24:20.863344+00', '2026-12-07 16:24:20.863344+00'),
	(109216136832023, 586247096632357, 3, 'Ryd op efter dig i haven', 'Redskaber tilbage i skuret, og affald i de rigtige spande.', '2026-12-07 16:24:20.867847+00', '2026-12-07 16:24:20.867847+00'),
	(321258591913123, 586247096632357, 4, 'Spørg før du høster', NULL, '2026-12-07 16:24:20.871915+00', '2026-12-07 16:24:20.871915+00'),
	(548975602582601, 586247096632357, 5, 'Hunde i snor', 'Også de små.', '2026-12-07 16:24:20.876601+00', '2026-12-07 16:24:20.876601+00'),
	(285910714164417, 900194175677628, 1, 'Del aldrig et medlems oplysninger', 'Heller ikke i et skærmbillede.', '2026-12-07 16:24:20.881164+00', '2026-12-07 16:24:20.881164+00'),
	(512213028279364, 900194175677628, 2, 'Svar inden for et døgn', NULL, '2026-12-07 16:24:20.885263+00', '2026-12-07 16:24:20.885263+00'),
	(967595400221820, 472045609247864, 1, 'Ikke et ord til resten af klubben', NULL, '2026-12-07 16:24:20.889372+00', '2026-12-07 16:24:20.889372+00'),
	(700014859646003, 163311912076323, 1, 'Referater er fortrolige', NULL, '2026-12-07 16:24:20.893196+00', '2026-12-07 16:24:20.893196+00'),
	(781013876102263, 137785707447300, 1, 'Nøglen afleveres samme dag', NULL, '2026-12-07 16:24:20.897267+00', '2026-12-07 16:24:20.897267+00');


--
-- Data for Name: group_stat_snapshots; Type: TABLE DATA; Schema: public; Owner: -
--



--
-- Data for Name: verification_providers; Type: TABLE DATA; Schema: public; Owner: -
--



--
-- Data for Name: group_verification_rules; Type: TABLE DATA; Schema: public; Owner: -
--



--
-- Data for Name: held_conversation_joins; Type: TABLE DATA; Schema: public; Owner: -
--



--
-- Data for Name: held_group_creations; Type: TABLE DATA; Schema: public; Owner: -
--



--
-- Data for Name: held_joins; Type: TABLE DATA; Schema: public; Owner: -
--



--
-- Data for Name: idempotency_keys; Type: TABLE DATA; Schema: public; Owner: -
--

INSERT INTO public.idempotency_keys (user_id, key, request_hash, status, body, location, created_at) VALUES
	(972024867742770, '35b917b8e7dee0cc009105412f62ed09', '8d116cadedfb674c10183f165157497a2d0d497dbeb33e0125b0f2d3a8f45952', 201, '{"id": 586247096632357, "can": {"join": false, "move": true, "leave": true, "react": true, "invite": true, "comment": true, "moderate": true, "withdraw": false, "administer": true, "createPost": true, "readContent": true, "createSubGroup": true, "uploadDocument": true}, "name": "Haveklubben Østerbro", "slug": "586247096632357", "depth": 1, "point": null, "audience": null, "ancestors": [], "createdAt": "2026-12-07T16:24:16.971Z", "hiddenTabs": [], "description": "Vi dyrker grøntsager, bytter stiklinger og hjælper hinanden med bedene i fælleshaven bag Sankt Kjelds Plads.", "isFavourite": false, "isFollowing": false, "memberCount": 1, "parentGroup": null, "unreadCount": 0, "baseLocation": null, "privacyLevel": "public_group", "sidebarCards": [], "whoCanInvite": "admins", "coverImageUrl": null, "coverThumbUrl": null, "documentCount": 0, "pendingCounts": {"flags": 0, "requests": 0, "spamReports": 0}, "subGroupCount": 0, "coverSquareUrl": null, "moderationMode": "flag_mode", "coverThumbUrl2x": null, "descriptionHtml": "<p>Vi dyrker grøntsager, bytter stiklinger og hjælper hinanden med bedene i fælleshaven bag Sankt Kjelds Plads.</p>", "joinRequirement": null, "welcomeGreeting": "Vi dyrker grøntsager, bytter stiklinger og hjælper hinanden med bedene i fælleshaven bag Sankt Kjelds Plads.", "allowPublicPosts": true, "coverSquareUrl2x": null, "customEmojiCount": 0, "memberCountBasis": "live", "requiresApproval": false, "sharePostsInChat": false, "viewerMembership": {"role": "admin", "status": "active", "isFavourite": false, "showWelcome": false, "suspendedUntil": null, "suspensionReason": null}, "descriptionBlocks": [{"type": "paragraph", "content": [{"text": "Vi dyrker grøntsager, bytter stiklinger og hjælper hinanden med bedene i fælleshaven bag Sankt Kjelds Plads.", "type": "text"}]}], "shareEventsInChat": false, "allowAnonymousPosts": false, "customEmojisEnabled": true, "applicationQuestions": [], "customEmojisWhoCanAdd": "admins_only", "documentsWhoCanUpload": "moderators_only"}', NULL, '2026-12-07 16:24:16.971312+00'),
	(604834873181411, '094b012a6ff9473ccaa57b1278930d2d', 'ca1158686a73815f36078ab2ed255aa87cf82e817f7f94730da1ef6072efe8ef', 201, '{"id": 415331869799554, "can": {"join": false, "move": true, "leave": true, "react": true, "invite": true, "comment": true, "moderate": true, "withdraw": false, "administer": true, "createPost": true, "readContent": true, "createSubGroup": true, "uploadDocument": true}, "name": "Strikkecafé i Aarhus", "slug": "415331869799554", "depth": 1, "point": null, "audience": null, "ancestors": [], "createdAt": "2026-12-07T16:24:17.025Z", "hiddenTabs": [], "description": "Hver tirsdag på biblioteket. Alle niveauer er velkomne — tag dit eget garn med.", "isFavourite": false, "isFollowing": false, "memberCount": 1, "parentGroup": null, "unreadCount": 0, "baseLocation": null, "privacyLevel": "public_group", "sidebarCards": [], "whoCanInvite": "admins", "coverImageUrl": null, "coverThumbUrl": null, "documentCount": 0, "pendingCounts": {"flags": 0, "requests": 0, "spamReports": 0}, "subGroupCount": 0, "coverSquareUrl": null, "moderationMode": "flag_mode", "coverThumbUrl2x": null, "descriptionHtml": "<p>Hver tirsdag på biblioteket. Alle niveauer er velkomne — tag dit eget garn med.</p>", "joinRequirement": null, "welcomeGreeting": "Hver tirsdag på biblioteket. Alle niveauer er velkomne — tag dit eget garn med.", "allowPublicPosts": true, "coverSquareUrl2x": null, "customEmojiCount": 0, "memberCountBasis": "live", "requiresApproval": false, "sharePostsInChat": false, "viewerMembership": {"role": "admin", "status": "active", "isFavourite": false, "showWelcome": false, "suspendedUntil": null, "suspensionReason": null}, "descriptionBlocks": [{"type": "paragraph", "content": [{"text": "Hver tirsdag på biblioteket. Alle niveauer er velkomne — tag dit eget garn med.", "type": "text"}]}], "shareEventsInChat": false, "allowAnonymousPosts": false, "customEmojisEnabled": true, "applicationQuestions": [], "customEmojisWhoCanAdd": "admins_only", "documentsWhoCanUpload": "moderators_only"}', NULL, '2026-12-07 16:24:17.025827+00'),
	(253696987362463, 'ddcde8d88216cee7f53498f29ba1a5b1', '2487db33fa2e723868702ee611adb528da7dc03950eaea08604afa2742e9215b', 201, '{"id": 192228932138207, "can": {"join": false, "move": true, "leave": true, "react": true, "invite": true, "comment": true, "moderate": true, "withdraw": false, "administer": true, "createPost": true, "readContent": true, "createSubGroup": true, "uploadDocument": true}, "name": "Løbeklubben Valby", "slug": "192228932138207", "depth": 1, "point": null, "audience": null, "ancestors": [], "createdAt": "2026-12-07T16:24:17.052Z", "hiddenTabs": [], "description": "Rolige ture i Valbyparken og rundt om Damhussøen. Vi venter på hinanden.", "isFavourite": false, "isFollowing": false, "memberCount": 1, "parentGroup": null, "unreadCount": 0, "baseLocation": null, "privacyLevel": "public_group", "sidebarCards": [], "whoCanInvite": "admins", "coverImageUrl": null, "coverThumbUrl": null, "documentCount": 0, "pendingCounts": {"flags": 0, "requests": 0, "spamReports": 0}, "subGroupCount": 0, "coverSquareUrl": null, "moderationMode": "flag_mode", "coverThumbUrl2x": null, "descriptionHtml": "<p>Rolige ture i Valbyparken og rundt om Damhussøen. Vi venter på hinanden.</p>", "joinRequirement": null, "welcomeGreeting": "Rolige ture i Valbyparken og rundt om Damhussøen. Vi venter på hinanden.", "allowPublicPosts": true, "coverSquareUrl2x": null, "customEmojiCount": 0, "memberCountBasis": "live", "requiresApproval": false, "sharePostsInChat": false, "viewerMembership": {"role": "admin", "status": "active", "isFavourite": false, "showWelcome": false, "suspendedUntil": null, "suspensionReason": null}, "descriptionBlocks": [{"type": "paragraph", "content": [{"text": "Rolige ture i Valbyparken og rundt om Damhussøen. Vi venter på hinanden.", "type": "text"}]}], "shareEventsInChat": false, "allowAnonymousPosts": false, "customEmojisEnabled": true, "applicationQuestions": [], "customEmojisWhoCanAdd": "admins_only", "documentsWhoCanUpload": "moderators_only"}', NULL, '2026-12-07 16:24:17.052847+00'),
	(504181135021108, 'e865f63380d14edc58365993751ff28f', 'a8f54013c7b70fe59d521fc5463fe5d30e6bc4eaf98912fc3e1f51c76b08f81c', 201, '{"id": 472045609247864, "can": {"join": false, "move": true, "leave": true, "react": true, "invite": true, "comment": true, "moderate": true, "withdraw": false, "administer": true, "createPost": true, "readContent": true, "createSubGroup": true, "uploadDocument": true}, "name": "Planlægning af sommerfesten", "slug": "472045609247864", "depth": 1, "point": null, "audience": null, "ancestors": [], "createdAt": "2026-12-07T16:24:17.077Z", "hiddenTabs": [], "description": "Hemmelig gruppe — festen skal være en overraskelse for resten af klubben.", "isFavourite": false, "isFollowing": false, "memberCount": 1, "parentGroup": null, "unreadCount": 0, "baseLocation": null, "privacyLevel": "secret_group", "sidebarCards": [], "whoCanInvite": "admins", "coverImageUrl": null, "coverThumbUrl": null, "documentCount": 0, "pendingCounts": {"flags": 0, "requests": 0, "spamReports": 0}, "subGroupCount": 0, "coverSquareUrl": null, "moderationMode": "flag_mode", "coverThumbUrl2x": null, "descriptionHtml": "<p>Hemmelig gruppe — festen skal være en overraskelse for resten af klubben.</p>", "joinRequirement": null, "welcomeGreeting": "Hemmelig gruppe — festen skal være en overraskelse for resten af klubben.", "allowPublicPosts": true, "coverSquareUrl2x": null, "customEmojiCount": 0, "memberCountBasis": "live", "requiresApproval": true, "sharePostsInChat": false, "viewerMembership": {"role": "admin", "status": "active", "isFavourite": false, "showWelcome": false, "suspendedUntil": null, "suspensionReason": null}, "descriptionBlocks": [{"type": "paragraph", "content": [{"text": "Hemmelig gruppe — festen skal være en overraskelse for resten af klubben.", "type": "text"}]}], "shareEventsInChat": false, "allowAnonymousPosts": false, "customEmojisEnabled": true, "applicationQuestions": [], "customEmojisWhoCanAdd": "admins_only", "documentsWhoCanUpload": "moderators_only"}', NULL, '2026-12-07 16:24:17.077287+00'),
	(504181135021108, '7eb15f03175a517dc98710497bb78d0a', '5b6f1c22bb43f1224a0c71890e10a7c9e9013fe5adab52068a48fd658d8c7948', 201, '{"id": 900194175677628, "can": {"join": false, "move": true, "leave": true, "react": true, "invite": true, "comment": true, "moderate": true, "withdraw": false, "administer": true, "createPost": true, "readContent": true, "createSubGroup": true, "uploadDocument": true}, "name": "Digitale frivillige", "slug": "900194175677628", "depth": 1, "point": null, "audience": null, "ancestors": [], "createdAt": "2026-12-07T16:24:17.096Z", "hiddenTabs": [], "description": "Vi hjælper medlemmerne i gang med Theta. Spørgsmål og erfaringer deles her.", "isFavourite": false, "isFollowing": false, "memberCount": 1, "parentGroup": null, "unreadCount": 0, "baseLocation": null, "privacyLevel": "private_group", "sidebarCards": [], "whoCanInvite": "admins", "coverImageUrl": null, "coverThumbUrl": null, "documentCount": 0, "pendingCounts": {"flags": 0, "requests": 0, "spamReports": 0}, "subGroupCount": 0, "coverSquareUrl": null, "moderationMode": "flag_mode", "coverThumbUrl2x": null, "descriptionHtml": "<p>Vi hjælper medlemmerne i gang med Theta. Spørgsmål og erfaringer deles her.</p>", "joinRequirement": null, "welcomeGreeting": "Vi hjælper medlemmerne i gang med Theta. Spørgsmål og erfaringer deles her.", "allowPublicPosts": true, "coverSquareUrl2x": null, "customEmojiCount": 0, "memberCountBasis": "live", "requiresApproval": true, "sharePostsInChat": false, "viewerMembership": {"role": "admin", "status": "active", "isFavourite": false, "showWelcome": false, "suspendedUntil": null, "suspensionReason": null}, "descriptionBlocks": [{"type": "paragraph", "content": [{"text": "Vi hjælper medlemmerne i gang med Theta. Spørgsmål og erfaringer deles her.", "type": "text"}]}], "shareEventsInChat": false, "allowAnonymousPosts": false, "customEmojisEnabled": true, "applicationQuestions": [], "customEmojisWhoCanAdd": "admins_only", "documentsWhoCanUpload": "moderators_only"}', NULL, '2026-12-07 16:24:17.09691+00'),
	(815535209342132, '2afbd2ffa23f90b67ee6e9d1f016f67b', 'b661388efeea95376494c2d1e3644c085f3cbe3d3d2ddd927dd84c8fbbe1517c', 201, '{"id": 223244206818538, "can": {"join": false, "move": true, "leave": true, "react": true, "invite": true, "comment": true, "moderate": true, "withdraw": false, "administer": true, "createPost": true, "readContent": true, "createSubGroup": true, "uploadDocument": true}, "name": "Fuglekiggere på Amager", "slug": "223244206818538", "depth": 1, "point": null, "audience": null, "ancestors": [], "createdAt": "2026-12-07T16:24:17.119Z", "hiddenTabs": [], "description": "Ture på Vestamager og i Kalvebod Fælled. Kikkert kan lånes.", "isFavourite": false, "isFollowing": false, "memberCount": 1, "parentGroup": null, "unreadCount": 0, "baseLocation": null, "privacyLevel": "public_group", "sidebarCards": [], "whoCanInvite": "admins", "coverImageUrl": null, "coverThumbUrl": null, "documentCount": 0, "pendingCounts": {"flags": 0, "requests": 0, "spamReports": 0}, "subGroupCount": 0, "coverSquareUrl": null, "moderationMode": "flag_mode", "coverThumbUrl2x": null, "descriptionHtml": "<p>Ture på Vestamager og i Kalvebod Fælled. Kikkert kan lånes.</p>", "joinRequirement": null, "welcomeGreeting": "Ture på Vestamager og i Kalvebod Fælled. Kikkert kan lånes.", "allowPublicPosts": true, "coverSquareUrl2x": null, "customEmojiCount": 0, "memberCountBasis": "live", "requiresApproval": false, "sharePostsInChat": false, "viewerMembership": {"role": "admin", "status": "active", "isFavourite": false, "showWelcome": false, "suspendedUntil": null, "suspensionReason": null}, "descriptionBlocks": [{"type": "paragraph", "content": [{"text": "Ture på Vestamager og i Kalvebod Fælled. Kikkert kan lånes.", "type": "text"}]}], "shareEventsInChat": false, "allowAnonymousPosts": false, "customEmojisEnabled": true, "applicationQuestions": [], "customEmojisWhoCanAdd": "admins_only", "documentsWhoCanUpload": "moderators_only"}', NULL, '2026-12-07 16:24:17.119022+00'),
	(972024867742770, 'df163305ae924edd88662b3bd558d186', 'f4474d1f3e373ab99e168608d035b3afc062227b88b167fbf7937f51d620df29', 201, '{"id": 163311912076323, "can": {"join": false, "move": true, "leave": true, "react": true, "invite": true, "comment": true, "moderate": true, "withdraw": false, "administer": true, "createPost": true, "readContent": true, "createSubGroup": true, "uploadDocument": true}, "name": "Bestyrelsen", "slug": "163311912076323", "depth": 2, "point": null, "audience": "members_only", "ancestors": [{"id": 586247096632357, "name": "Haveklubben Østerbro", "slug": "586247096632357", "depth": 1}], "createdAt": "2026-12-07T16:24:17.140Z", "hiddenTabs": [], "description": "Bestyrelsens arbejdsrum: referater, budget og beslutninger.", "isFavourite": false, "isFollowing": false, "memberCount": 1, "parentGroup": {"id": 586247096632357, "name": "Haveklubben Østerbro", "slug": "586247096632357"}, "unreadCount": 0, "baseLocation": null, "privacyLevel": "private_group", "sidebarCards": [], "whoCanInvite": "admins", "coverImageUrl": null, "coverThumbUrl": null, "documentCount": 0, "pendingCounts": {"flags": 0, "requests": 0, "spamReports": 0}, "subGroupCount": 0, "coverSquareUrl": null, "moderationMode": "flag_mode", "coverThumbUrl2x": null, "descriptionHtml": "<p>Bestyrelsens arbejdsrum: referater, budget og beslutninger.</p>", "joinRequirement": null, "welcomeGreeting": "Bestyrelsens arbejdsrum: referater, budget og beslutninger.", "allowPublicPosts": true, "coverSquareUrl2x": null, "customEmojiCount": 0, "memberCountBasis": "live", "requiresApproval": true, "sharePostsInChat": false, "viewerMembership": {"role": "admin", "status": "active", "isFavourite": false, "showWelcome": false, "suspendedUntil": null, "suspensionReason": null}, "descriptionBlocks": [{"type": "paragraph", "content": [{"text": "Bestyrelsens arbejdsrum: referater, budget og beslutninger.", "type": "text"}]}], "shareEventsInChat": false, "allowAnonymousPosts": false, "customEmojisEnabled": true, "applicationQuestions": [], "customEmojisWhoCanAdd": "admins_only", "documentsWhoCanUpload": "moderators_only"}', NULL, '2026-12-07 16:24:17.140317+00'),
	(972024867742770, 'a85fb9c21add8bffee4bb6d176f7b924', 'd718724f0670f25fa0e9bedf805177b5fceef0f3be7ee1cebf8d71d6ceb15715', 201, '{"id": 796757321286687, "can": {"pin": true, "edit": true, "flag": false, "hide": true, "react": true, "unpin": false, "delete": true, "unhide": false, "comment": true, "makePublic": false, "makePrivate": false, "shareInChat": false, "reportIllegal": false, "addToDocuments": true, "removalNotifiesAuthor": false}, "group": {"id": 586247096632357, "name": "Haveklubben Østerbro", "slug": "586247096632357"}, "polls": [{"id": 210556440077539, "can": {"vote": true}, "max": null, "min": null, "name": "Hvilken dag passer dig?", "type": "regular", "status": "open", "closeAt": null, "myVotes": [], "options": [{"html": "Lørdag d. 12.", "digest": "4c8ae05c5efabe4264f54a4087475bfb50be4dc9", "voters": [], "voteCount": 0}, {"html": "Søndag d. 13.", "digest": "5b77af0ca7b4794564348aec51ddd53df6987e6d", "voters": [], "voteCount": 0}, {"html": "Lørdag d. 19.", "digest": "aba77cedf6acd33002980e333c5ee590da517fca", "voters": [], "voteCount": 0}], "results": "always", "chartType": "bar", "voterCount": 0, "votersVisible": false}], "title": "Arbejdsdag i haven", "author": {"id": 972024867742770, "name": "Mette Jensen", "isBot": false, "avatar": {"large": "/api/v1/media/letter-avatars/M/4/256.png", "small": "/api/v1/media/letter-avatars/M/4/48.png", "medium": "/api/v1/media/letter-avatars/M/4/96.png"}}, "viaApp": null, "appCard": null, "excerpt": "Hej alle sammen! Foråret er på vej, og bedene trænger til en kærlig hånd. Vi mødes ved redskabsskuret og tager det i tre hold: Lugning af krydderurtebedet Beskæring af æbletræerne Oprydning i kompostbunkerne Der er kaffe og kage bagefter. Stem på datoen herunder.", "bodyHtml": "<p>Hej alle sammen! Foråret er på vej, og bedene trænger til en kærlig hånd.</p>\n<p>Vi mødes ved redskabsskuret og tager det i tre hold:</p>\n<ul>\n<li>Lugning af krydderurtebedet</li>\n<li>Beskæring af æbletræerne</li>\n<li>Oprydning i kompostbunkerne</li>\n</ul>\n<p>Der er kaffe og kage bagefter. Stem på datoen herunder.</p>", "bumpedAt": "2026-12-07T16:24:17.160Z", "comments": [], "editedAt": null, "isHidden": false, "isPinned": false, "isPublic": false, "broadcast": null, "createdAt": "2026-12-07T16:24:17.160Z", "permalink": "/grupper/586247096632357/opslag/796757321286687", "reactions": {"mine": null, "counts": []}, "bodyBlocks": [{"type": "paragraph", "content": [{"text": "Hej alle sammen! Foråret er på vej, og bedene trænger til en kærlig hånd.", "type": "text"}]}, {"type": "paragraph", "content": [{"text": "Vi mødes ved redskabsskuret og tager det i tre hold:", "type": "text"}]}, {"type": "list", "items": [[{"type": "paragraph", "content": [{"text": "Lugning af krydderurtebedet", "type": "text"}]}], [{"type": "paragraph", "content": [{"text": "Beskæring af æbletræerne", "type": "text"}]}], [{"type": "paragraph", "content": [{"text": "Oprydning i kompostbunkerne", "type": "text"}]}]], "ordered": false}, {"type": "paragraph", "content": [{"text": "Der er kaffe og kage bagefter. Stem på datoen herunder.", "type": "text"}]}], "bodyFormat": 1, "replyCount": 0, "attachments": [], "authorBadge": null, "isAnonymous": false, "publishedAt": "2026-12-07T16:24:17.160Z", "isBookmarked": false, "viewerLastSeenAt": null, "authorAffiliation": null, "anonymousAuthorRef": null, "notificationsMuted": false, "unreadCommentCount": 0, "topLevelCommentCount": 0, "dismissedLinkPreviewUrl": null}', NULL, '2026-12-07 16:24:17.160762+00'),
	(699666696811555, 'b45a90bcb090f7cc2da4861cbd5cb0e3', '102eb1c1ba733b335b18b0c60e15b71c98c88470f61a46bc3ba6a918b318be74', 201, '{"id": 269942884836523, "can": {"edit": true, "flag": false, "hide": false, "react": true, "reply": true, "delete": true, "unhide": false, "reportIllegal": false, "addToDocuments": false, "removalNotifiesAuthor": false}, "depth": 0, "state": "comment", "author": {"id": 699666696811555, "name": "Jens Nielsen", "isBot": false, "avatar": {"large": "/api/v1/media/letter-avatars/J/10/256.png", "small": "/api/v1/media/letter-avatars/J/10/48.png", "medium": "/api/v1/media/letter-avatars/J/10/96.png"}}, "viaApp": null, "bodyHtml": "<p>Jeg tager gerne æbletræerne. Har nogen en ordentlig grensaks?</p>", "editedAt": null, "isHidden": false, "parentId": null, "createdAt": "2026-12-07T16:24:17.349Z", "reactions": {"mine": null, "counts": []}, "bodyBlocks": [{"type": "paragraph", "content": [{"text": "Jeg tager gerne æbletræerne. Har nogen en ordentlig grensaks?", "type": "text"}]}], "bodyFormat": 1, "replyCount": 0, "attachments": [], "authorBadge": null, "isAnonymous": false, "publishedAt": "2026-12-07T16:24:17.349Z", "authorAffiliation": null, "anonymousAuthorRef": null, "byAnonymousPostAuthor": false, "dismissedLinkPreviewUrl": null}', NULL, '2026-12-07 16:24:17.349044+00'),
	(253696987362463, '21174e64ae67c79370b46a40e964a92b', 'd476254e2bea9a5d7961b5f51d07a14f52f1c1d4543a43b07a40e63bfd30d2a1', 201, '{"id": 477488824607873, "can": {"edit": true, "flag": false, "hide": false, "react": true, "reply": true, "delete": true, "unhide": false, "reportIllegal": false, "addToDocuments": false, "removalNotifiesAuthor": false}, "depth": 0, "state": "comment", "author": {"id": 253696987362463, "name": "Ole Pedersen", "isBot": false, "avatar": {"large": "/api/v1/media/letter-avatars/O/0/256.png", "small": "/api/v1/media/letter-avatars/O/0/48.png", "medium": "/api/v1/media/letter-avatars/O/0/96.png"}}, "viaApp": null, "bodyHtml": "<p>Jeg har en, du kan låne. Den ligger i skuret.</p>", "editedAt": null, "isHidden": false, "parentId": null, "createdAt": "2026-12-07T16:24:17.407Z", "reactions": {"mine": null, "counts": []}, "bodyBlocks": [{"type": "paragraph", "content": [{"text": "Jeg har en, du kan låne. Den ligger i skuret.", "type": "text"}]}], "bodyFormat": 1, "replyCount": 0, "attachments": [], "authorBadge": null, "isAnonymous": false, "publishedAt": "2026-12-07T16:24:17.407Z", "authorAffiliation": null, "anonymousAuthorRef": null, "byAnonymousPostAuthor": false, "dismissedLinkPreviewUrl": null}', NULL, '2026-12-07 16:24:17.407938+00'),
	(604834873181411, 'ee4cf2b7858abc8a83613a7601530478', 'e90fdae66957dfa27b1d8250017a3ac4e7ba2c62f43872165628daf15267de30', 201, '{"id": 801544402998330, "can": {"edit": true, "flag": false, "hide": false, "react": true, "reply": true, "delete": true, "unhide": false, "reportIllegal": false, "addToDocuments": false, "removalNotifiesAuthor": false}, "depth": 0, "state": "comment", "author": {"id": 604834873181411, "name": "Anne Larsen", "isBot": false, "avatar": {"large": "/api/v1/media/letter-avatars/A/5/256.png", "small": "/api/v1/media/letter-avatars/A/5/48.png", "medium": "/api/v1/media/letter-avatars/A/5/96.png"}}, "viaApp": null, "bodyHtml": "<p>Jeg kan desværre kun om søndagen, men så kommer jeg med kage 🍰</p>", "editedAt": null, "isHidden": false, "parentId": null, "createdAt": "2026-12-07T16:24:17.448Z", "reactions": {"mine": null, "counts": []}, "bodyBlocks": [{"type": "paragraph", "content": [{"text": "Jeg kan desværre kun om søndagen, men så kommer jeg med kage 🍰", "type": "text"}]}], "bodyFormat": 1, "replyCount": 0, "attachments": [], "authorBadge": null, "isAnonymous": false, "publishedAt": "2026-12-07T16:24:17.448Z", "authorAffiliation": null, "anonymousAuthorRef": null, "byAnonymousPostAuthor": false, "dismissedLinkPreviewUrl": null}', NULL, '2026-12-07 16:24:17.448069+00'),
	(815535209342132, '0513da65bddc3ab2f6b3ebed869fceb8', '592cfb324c24861ec08204d75afc82f76977fc1904c6f793ccc440c95f30d3d4', 201, '{"id": 598023849841673, "can": {"pin": false, "edit": true, "flag": false, "hide": false, "react": true, "unpin": false, "delete": true, "unhide": false, "comment": true, "makePublic": false, "makePrivate": false, "shareInChat": false, "reportIllegal": false, "addToDocuments": false, "removalNotifiesAuthor": false}, "group": {"id": 586247096632357, "name": "Haveklubben Østerbro", "slug": "586247096632357"}, "polls": [], "title": null, "author": {"id": 815535209342132, "name": "Søren Madsen", "isBot": false, "avatar": {"large": "/api/v1/media/letter-avatars/S/10/256.png", "small": "/api/v1/media/letter-avatars/S/10/48.png", "medium": "/api/v1/media/letter-avatars/S/10/96.png"}}, "viaApp": null, "appCard": null, "excerpt": "Nogen der vil bytte squashplanter for tomatplanter? Jeg har sået alt for mange 😅", "bodyHtml": "<p>Nogen der vil bytte squashplanter for tomatplanter? Jeg har sået alt for mange 😅</p>", "bumpedAt": "2026-12-07T16:24:17.487Z", "comments": [], "editedAt": null, "isHidden": false, "isPinned": false, "isPublic": false, "broadcast": null, "createdAt": "2026-12-07T16:24:17.487Z", "permalink": "/grupper/586247096632357/opslag/598023849841673", "reactions": {"mine": null, "counts": []}, "bodyBlocks": [{"type": "paragraph", "content": [{"text": "Nogen der vil bytte squashplanter for tomatplanter? Jeg har sået alt for mange 😅", "type": "text"}]}], "bodyFormat": 1, "replyCount": 0, "attachments": [], "authorBadge": null, "isAnonymous": false, "publishedAt": "2026-12-07T16:24:17.487Z", "isBookmarked": false, "viewerLastSeenAt": null, "authorAffiliation": null, "anonymousAuthorRef": null, "notificationsMuted": false, "unreadCommentCount": 0, "topLevelCommentCount": 0, "dismissedLinkPreviewUrl": null}', NULL, '2026-12-07 16:24:17.487455+00'),
	(972024867742770, 'ab0312be327c6f7ccd9ee603852e17f7', 'ee28414679f370e03818426114e93203757c40c989a158c0b876e8b0e62d4068', 201, '{"id": 817820336018587, "can": {"edit": true, "flag": false, "hide": true, "react": true, "reply": true, "delete": true, "unhide": false, "reportIllegal": false, "addToDocuments": true, "removalNotifiesAuthor": false}, "depth": 0, "state": "comment", "author": {"id": 972024867742770, "name": "Mette Jensen", "isBot": false, "avatar": {"large": "/api/v1/media/letter-avatars/M/4/256.png", "small": "/api/v1/media/letter-avatars/M/4/48.png", "medium": "/api/v1/media/letter-avatars/M/4/96.png"}}, "viaApp": null, "bodyHtml": "<p>Ja tak! Jeg har tre ekstra tomater af sorten Gardener’s Delight.</p>", "editedAt": null, "isHidden": false, "parentId": null, "createdAt": "2026-12-07T16:24:17.540Z", "reactions": {"mine": null, "counts": []}, "bodyBlocks": [{"type": "paragraph", "content": [{"text": "Ja tak! Jeg har tre ekstra tomater af sorten Gardener’s Delight.", "type": "text"}]}], "bodyFormat": 1, "replyCount": 0, "attachments": [], "authorBadge": null, "isAnonymous": false, "publishedAt": "2026-12-07T16:24:17.540Z", "authorAffiliation": null, "anonymousAuthorRef": null, "byAnonymousPostAuthor": false, "dismissedLinkPreviewUrl": null}', NULL, '2026-12-07 16:24:17.540683+00'),
	(253696987362463, '471c36b34db5cf2e564fd4bd49153641', '145e886896227effd30d57bf38644d2ff439562e64b51e101d833363bc11f2b6', 201, '{"id": 890331640390664, "can": {"pin": false, "edit": true, "flag": false, "hide": false, "react": true, "unpin": false, "delete": true, "unhide": false, "comment": true, "makePublic": false, "makePrivate": false, "shareInChat": false, "reportIllegal": false, "addToDocuments": false, "removalNotifiesAuthor": false}, "group": {"id": 586247096632357, "name": "Haveklubben Østerbro", "slug": "586247096632357"}, "polls": [], "title": "Fællesspisningsarrangementet i juni", "author": {"id": 253696987362463, "name": "Ole Pedersen", "isBot": false, "avatar": {"large": "/api/v1/media/letter-avatars/O/0/256.png", "small": "/api/v1/media/letter-avatars/O/0/48.png", "medium": "/api/v1/media/letter-avatars/O/0/96.png"}}, "viaApp": null, "appCard": null, "excerpt": "Vi gentager succesen fra sidste år med fællesspisning i haven. Alle tager en ret med, og vi sørger for borde, bænke og lys. Skriv hvis du vil hjælpe med opstilling — @Mette Jensen har allerede sagt ja til at stå for musikken.", "bodyHtml": "<p>Vi gentager succesen fra sidste år med fællesspisning i haven. Alle tager en ret med, og vi sørger for borde, bænke og lys. Skriv hvis du vil hjælpe med opstilling — <a href=\"/profil/972024867742770\" class=\"mention\" data-user-id=\"972024867742770\">@Mette Jensen</a> har allerede sagt ja til at stå for musikken.</p>", "bumpedAt": "2026-12-07T16:24:17.575Z", "comments": [], "editedAt": null, "isHidden": false, "isPinned": false, "isPublic": false, "broadcast": null, "createdAt": "2026-12-07T16:24:17.575Z", "permalink": "/grupper/586247096632357/opslag/890331640390664", "reactions": {"mine": null, "counts": []}, "bodyBlocks": [{"type": "paragraph", "content": [{"text": "Vi gentager succesen fra sidste år med fællesspisning i haven. Alle tager en ret med, og vi sørger for borde, bænke og lys. Skriv hvis du vil hjælpe med opstilling — ", "type": "text"}, {"name": "Mette Jensen", "type": "mention", "userId": 972024867742770}, {"text": " har allerede sagt ja til at stå for musikken.", "type": "text"}]}], "bodyFormat": 1, "replyCount": 0, "attachments": [], "authorBadge": null, "isAnonymous": false, "publishedAt": "2026-12-07T16:24:17.575Z", "isBookmarked": false, "viewerLastSeenAt": null, "authorAffiliation": null, "anonymousAuthorRef": null, "notificationsMuted": false, "unreadCommentCount": 0, "topLevelCommentCount": 0, "dismissedLinkPreviewUrl": null}', NULL, '2026-12-07 16:24:17.575424+00'),
	(972024867742770, 'e712aa2b708f8ae2ec59bb15893241dd', 'ad0364479d7359fdbd467fa6e9be264e96598cef7a88110e8f502a831e61c326', 201, '{"id": 426478196868257, "can": {"pin": true, "edit": true, "flag": false, "hide": true, "react": true, "unpin": false, "delete": true, "unhide": false, "comment": true, "makePublic": false, "makePrivate": false, "shareInChat": false, "reportIllegal": false, "addToDocuments": true, "removalNotifiesAuthor": false}, "group": {"id": 163311912076323, "name": "Bestyrelsen", "slug": "163311912076323"}, "polls": [], "title": "Referat fra bestyrelsesmødet", "author": {"id": 972024867742770, "name": "Mette Jensen", "isBot": false, "avatar": {"large": "/api/v1/media/letter-avatars/M/4/256.png", "small": "/api/v1/media/letter-avatars/M/4/48.png", "medium": "/api/v1/media/letter-avatars/M/4/96.png"}}, "viaApp": null, "appCard": null, "excerpt": "Kort referat: Budgettet for næste år er godkendt. Vi søger kommunen om et nyt redskabsskur. Næste møde er den første mandag i måneden. Sig til, hvis I har rettelser.", "bodyHtml": "<p>Kort referat:</p>\n<ol>\n<li>Budgettet for næste år er godkendt.</li>\n<li>Vi søger kommunen om et nyt redskabsskur.</li>\n<li>Næste møde er den første mandag i måneden.</li>\n</ol>\n<p>Sig til, hvis I har rettelser.</p>", "bumpedAt": "2026-12-07T16:24:17.642Z", "comments": [], "editedAt": null, "isHidden": false, "isPinned": false, "isPublic": false, "broadcast": null, "createdAt": "2026-12-07T16:24:17.642Z", "permalink": "/grupper/163311912076323/opslag/426478196868257", "reactions": {"mine": null, "counts": []}, "bodyBlocks": [{"type": "paragraph", "content": [{"text": "Kort referat:", "type": "text"}]}, {"type": "list", "items": [[{"type": "paragraph", "content": [{"text": "Budgettet for næste år er godkendt.", "type": "text"}]}], [{"type": "paragraph", "content": [{"text": "Vi søger kommunen om et nyt redskabsskur.", "type": "text"}]}], [{"type": "paragraph", "content": [{"text": "Næste møde er den første mandag i måneden.", "type": "text"}]}]], "ordered": true}, {"type": "paragraph", "content": [{"text": "Sig til, hvis I har rettelser.", "type": "text"}]}], "bodyFormat": 1, "replyCount": 0, "attachments": [], "authorBadge": null, "isAnonymous": false, "publishedAt": "2026-12-07T16:24:17.642Z", "isBookmarked": false, "viewerLastSeenAt": null, "authorAffiliation": {"id": 586247096632357, "name": "Haveklubben Østerbro", "slug": "586247096632357"}, "anonymousAuthorRef": null, "notificationsMuted": false, "unreadCommentCount": 0, "topLevelCommentCount": 0, "dismissedLinkPreviewUrl": null}', NULL, '2026-12-07 16:24:17.642056+00'),
	(699666696811555, '45668d422410d56df00e4f700ecc9980', '8e5882922b94ed5cb3fa70f305af746764b5ccf34b5187aef337d0d30ccae3c6', 201, '{"id": 830219497436226, "can": {"edit": true, "flag": false, "hide": false, "react": true, "reply": true, "delete": true, "unhide": false, "reportIllegal": false, "addToDocuments": false, "removalNotifiesAuthor": false}, "depth": 0, "state": "comment", "author": {"id": 699666696811555, "name": "Jens Nielsen", "isBot": false, "avatar": {"large": "/api/v1/media/letter-avatars/J/10/256.png", "small": "/api/v1/media/letter-avatars/J/10/48.png", "medium": "/api/v1/media/letter-avatars/J/10/96.png"}}, "viaApp": null, "bodyHtml": "<p>Tak for referatet. Ingen rettelser herfra.</p>", "editedAt": null, "isHidden": false, "parentId": null, "createdAt": "2026-12-07T16:24:17.659Z", "reactions": {"mine": null, "counts": []}, "bodyBlocks": [{"type": "paragraph", "content": [{"text": "Tak for referatet. Ingen rettelser herfra.", "type": "text"}]}], "bodyFormat": 1, "replyCount": 0, "attachments": [], "authorBadge": null, "isAnonymous": false, "publishedAt": "2026-12-07T16:24:17.659Z", "authorAffiliation": null, "anonymousAuthorRef": null, "byAnonymousPostAuthor": false, "dismissedLinkPreviewUrl": null}', NULL, '2026-12-07 16:24:17.659582+00'),
	(604834873181411, 'f228b4e3d94db80ee0b4cc63eba96a5e', '7713fd99a8fc9d79a80dde9141f6f8f8173c944df0a3a3a1524a17b6874bf26d', 201, '{"id": 420193304831069, "can": {"pin": true, "edit": true, "flag": false, "hide": true, "react": true, "unpin": false, "delete": true, "unhide": false, "comment": true, "makePublic": false, "makePrivate": false, "shareInChat": false, "reportIllegal": false, "addToDocuments": true, "removalNotifiesAuthor": false}, "group": {"id": 415331869799554, "name": "Strikkecafé i Aarhus", "slug": "415331869799554"}, "polls": [], "title": null, "author": {"id": 604834873181411, "name": "Anne Larsen", "isBot": false, "avatar": {"large": "/api/v1/media/letter-avatars/A/5/256.png", "small": "/api/v1/media/letter-avatars/A/5/48.png", "medium": "/api/v1/media/letter-avatars/A/5/96.png"}}, "viaApp": null, "appCard": null, "excerpt": "Se lige den hue, Karin strikkede færdig i går! Mønsteret hedder “Bølgen” og er gratis — jeg tager en udskrift med på tirsdag.", "bodyHtml": "<p>Se lige den hue, Karin strikkede færdig i går! Mønsteret hedder “Bølgen” og er gratis — jeg tager en udskrift med på tirsdag.</p>", "bumpedAt": "2026-12-07T16:24:17.690Z", "comments": [], "editedAt": null, "isHidden": false, "isPinned": false, "isPublic": false, "broadcast": null, "createdAt": "2026-12-07T16:24:17.690Z", "permalink": "/grupper/415331869799554/opslag/420193304831069", "reactions": {"mine": null, "counts": []}, "bodyBlocks": [{"type": "paragraph", "content": [{"text": "Se lige den hue, Karin strikkede færdig i går! Mønsteret hedder “Bølgen” og er gratis — jeg tager en udskrift med på tirsdag.", "type": "text"}]}], "bodyFormat": 1, "replyCount": 0, "attachments": [], "authorBadge": null, "isAnonymous": false, "publishedAt": "2026-12-07T16:24:17.690Z", "isBookmarked": false, "viewerLastSeenAt": null, "authorAffiliation": null, "anonymousAuthorRef": null, "notificationsMuted": false, "unreadCommentCount": 0, "topLevelCommentCount": 0, "dismissedLinkPreviewUrl": null}', NULL, '2026-12-07 16:24:17.690575+00'),
	(504181135021108, '274cf5d530a0da6532336e5d9a1daca9', '57965da984813d55a418aa0ece304f2a74e601d4572af8a78030040874cffdd8', 201, '{"id": 645726470894770, "can": {"edit": true, "flag": false, "hide": false, "react": true, "reply": true, "delete": true, "unhide": false, "reportIllegal": false, "addToDocuments": false, "removalNotifiesAuthor": false}, "depth": 0, "state": "comment", "author": {"id": 504181135021108, "name": "Karin Holm", "isBot": false, "avatar": {"large": "/api/v1/media/letter-avatars/K/5/256.png", "small": "/api/v1/media/letter-avatars/K/5/48.png", "medium": "/api/v1/media/letter-avatars/K/5/96.png"}}, "viaApp": null, "bodyHtml": "<p>Tak! Den tog kun tre aftener 🧶</p>", "editedAt": null, "isHidden": false, "parentId": null, "createdAt": "2026-12-07T16:24:17.730Z", "reactions": {"mine": null, "counts": []}, "bodyBlocks": [{"type": "paragraph", "content": [{"text": "Tak! Den tog kun tre aftener 🧶", "type": "text"}]}], "bodyFormat": 1, "replyCount": 0, "attachments": [], "authorBadge": null, "isAnonymous": false, "publishedAt": "2026-12-07T16:24:17.730Z", "authorAffiliation": null, "anonymousAuthorRef": null, "byAnonymousPostAuthor": false, "dismissedLinkPreviewUrl": null}', NULL, '2026-12-07 16:24:17.730585+00'),
	(972024867742770, '741f7382fbc826f810f2f2bb8b067d41', 'f4db647952d2338195b0e59211e205ea24068ea24016998b750d11d4e625533c', 201, '{"id": 679137651172514, "can": {"edit": true, "flag": false, "hide": false, "react": true, "reply": true, "delete": true, "unhide": false, "reportIllegal": false, "addToDocuments": false, "removalNotifiesAuthor": false}, "depth": 0, "state": "comment", "author": {"id": 972024867742770, "name": "Mette Jensen", "isBot": false, "avatar": {"large": "/api/v1/media/letter-avatars/M/4/256.png", "small": "/api/v1/media/letter-avatars/M/4/48.png", "medium": "/api/v1/media/letter-avatars/M/4/96.png"}}, "viaApp": null, "bodyHtml": "<p>Den er så fin. Jeg vil gerne have en kopi af mønsteret.</p>", "editedAt": null, "isHidden": false, "parentId": null, "createdAt": "2026-12-07T16:24:17.755Z", "reactions": {"mine": null, "counts": []}, "bodyBlocks": [{"type": "paragraph", "content": [{"text": "Den er så fin. Jeg vil gerne have en kopi af mønsteret.", "type": "text"}]}], "bodyFormat": 1, "replyCount": 0, "attachments": [], "authorBadge": null, "isAnonymous": false, "publishedAt": "2026-12-07T16:24:17.755Z", "authorAffiliation": null, "anonymousAuthorRef": null, "byAnonymousPostAuthor": false, "dismissedLinkPreviewUrl": null}', NULL, '2026-12-07 16:24:17.755221+00'),
	(972024867742770, '1e31f8699aeb995abaa4a39d91f366e1', 'ef5af532f5a669396c757455f81923b89a8d9520641aca9a297acc78c10e4ebf', 201, '{"id": 777321523459297, "can": {"pin": false, "edit": true, "flag": false, "hide": false, "react": true, "unpin": false, "delete": true, "unhide": false, "comment": true, "makePublic": false, "makePrivate": false, "shareInChat": false, "reportIllegal": false, "addToDocuments": false, "removalNotifiesAuthor": false}, "group": {"id": 415331869799554, "name": "Strikkecafé i Aarhus", "slug": "415331869799554"}, "polls": [], "title": null, "author": {"id": 972024867742770, "name": "Mette Jensen", "isBot": false, "avatar": {"large": "/api/v1/media/letter-avatars/M/4/256.png", "small": "/api/v1/media/letter-avatars/M/4/48.png", "medium": "/api/v1/media/letter-avatars/M/4/96.png"}}, "viaApp": null, "appCard": null, "excerpt": "Er der nogen, der kan hjælpe mig med at samle masker op langs kanten? Jeg får altid huller.", "bodyHtml": "<p>Er der nogen, der kan hjælpe mig med at samle masker op langs kanten? Jeg får altid huller.</p>", "bumpedAt": "2026-12-07T16:24:17.781Z", "comments": [], "editedAt": null, "isHidden": false, "isPinned": false, "isPublic": false, "broadcast": null, "createdAt": "2026-12-07T16:24:17.781Z", "permalink": "/grupper/415331869799554/opslag/777321523459297", "reactions": {"mine": null, "counts": []}, "bodyBlocks": [{"type": "paragraph", "content": [{"text": "Er der nogen, der kan hjælpe mig med at samle masker op langs kanten? Jeg får altid huller.", "type": "text"}]}], "bodyFormat": 1, "replyCount": 0, "attachments": [], "authorBadge": null, "isAnonymous": false, "publishedAt": "2026-12-07T16:24:17.781Z", "isBookmarked": false, "viewerLastSeenAt": null, "authorAffiliation": null, "anonymousAuthorRef": null, "notificationsMuted": false, "unreadCommentCount": 0, "topLevelCommentCount": 0, "dismissedLinkPreviewUrl": null}', NULL, '2026-12-07 16:24:17.781202+00'),
	(604834873181411, '116b407290edb11e2aa3d76d89ef58c0', '6d28d87e23fc36fd40cb46057cf7682d92eecc9243bd17ac1615f472264d44d2', 201, '{"id": 402594665686242, "can": {"edit": true, "flag": false, "hide": true, "react": true, "reply": true, "delete": true, "unhide": false, "reportIllegal": false, "addToDocuments": true, "removalNotifiesAuthor": false}, "depth": 0, "state": "comment", "author": {"id": 604834873181411, "name": "Anne Larsen", "isBot": false, "avatar": {"large": "/api/v1/media/letter-avatars/A/5/256.png", "small": "/api/v1/media/letter-avatars/A/5/48.png", "medium": "/api/v1/media/letter-avatars/A/5/96.png"}}, "viaApp": null, "bodyHtml": "<p>Det viser jeg dig gerne på tirsdag. Tricket er at tage maskerne et halvt led inde.</p>", "editedAt": null, "isHidden": false, "parentId": null, "createdAt": "2026-12-07T16:24:17.800Z", "reactions": {"mine": null, "counts": []}, "bodyBlocks": [{"type": "paragraph", "content": [{"text": "Det viser jeg dig gerne på tirsdag. Tricket er at tage maskerne et halvt led inde.", "type": "text"}]}], "bodyFormat": 1, "replyCount": 0, "attachments": [], "authorBadge": null, "isAnonymous": false, "publishedAt": "2026-12-07T16:24:17.800Z", "authorAffiliation": null, "anonymousAuthorRef": null, "byAnonymousPostAuthor": false, "dismissedLinkPreviewUrl": null}', NULL, '2026-12-07 16:24:17.800927+00'),
	(253696987362463, 'a30fc898c7c7b56b0723b5ec6f007856', 'a9d678cdf282b98230cd29e0289a8c429b76c0a3bb1059ad4ad176b8410d72ab', 201, '{"id": 156449115132943, "can": {"pin": true, "edit": true, "flag": false, "hide": true, "react": true, "unpin": false, "delete": true, "unhide": false, "comment": true, "makePublic": false, "makePrivate": false, "shareInChat": false, "reportIllegal": false, "addToDocuments": true, "removalNotifiesAuthor": false}, "group": {"id": 192228932138207, "name": "Løbeklubben Valby", "slug": "192228932138207"}, "polls": [], "title": null, "author": {"id": 253696987362463, "name": "Ole Pedersen", "isBot": false, "avatar": {"large": "/api/v1/media/letter-avatars/O/0/256.png", "small": "/api/v1/media/letter-avatars/O/0/48.png", "medium": "/api/v1/media/letter-avatars/O/0/96.png"}}, "viaApp": null, "appCard": null, "excerpt": "Godt løbet i morges, alle sammen! 7 km i regnvejr — I er seje. 💪", "bodyHtml": "<p>Godt løbet i morges, alle sammen! 7 km i regnvejr — I er seje. 💪</p>", "bumpedAt": "2026-12-07T16:24:17.820Z", "comments": [], "editedAt": null, "isHidden": false, "isPinned": false, "isPublic": false, "broadcast": null, "createdAt": "2026-12-07T16:24:17.820Z", "permalink": "/grupper/192228932138207/opslag/156449115132943", "reactions": {"mine": null, "counts": []}, "bodyBlocks": [{"type": "paragraph", "content": [{"text": "Godt løbet i morges, alle sammen! 7 km i regnvejr — I er seje. 💪", "type": "text"}]}], "bodyFormat": 1, "replyCount": 0, "attachments": [], "authorBadge": null, "isAnonymous": false, "publishedAt": "2026-12-07T16:24:17.820Z", "isBookmarked": false, "viewerLastSeenAt": null, "authorAffiliation": null, "anonymousAuthorRef": null, "notificationsMuted": false, "unreadCommentCount": 0, "topLevelCommentCount": 0, "dismissedLinkPreviewUrl": null}', NULL, '2026-12-07 16:24:17.820986+00'),
	(699666696811555, 'e6b3a26449626be9ca11127f6c9fe0c7', 'dab6032ac5da283441f4944c20bd39b1a68323c19a6e73889cfe884a9bf1e4e5', 201, '{"id": 351627928048832, "can": {"edit": true, "flag": false, "hide": false, "react": true, "reply": true, "delete": true, "unhide": false, "reportIllegal": false, "addToDocuments": false, "removalNotifiesAuthor": false}, "depth": 0, "state": "comment", "author": {"id": 699666696811555, "name": "Jens Nielsen", "isBot": false, "avatar": {"large": "/api/v1/media/letter-avatars/J/10/256.png", "small": "/api/v1/media/letter-avatars/J/10/48.png", "medium": "/api/v1/media/letter-avatars/J/10/96.png"}}, "viaApp": null, "bodyHtml": "<p>Mine sko er stadig ikke tørre 😄</p>", "editedAt": null, "isHidden": false, "parentId": null, "createdAt": "2026-12-07T16:24:17.868Z", "reactions": {"mine": null, "counts": []}, "bodyBlocks": [{"type": "paragraph", "content": [{"text": "Mine sko er stadig ikke tørre 😄", "type": "text"}]}], "bodyFormat": 1, "replyCount": 0, "attachments": [], "authorBadge": null, "isAnonymous": false, "publishedAt": "2026-12-07T16:24:17.868Z", "authorAffiliation": null, "anonymousAuthorRef": null, "byAnonymousPostAuthor": false, "dismissedLinkPreviewUrl": null}', NULL, '2026-12-07 16:24:17.868299+00'),
	(504181135021108, '0a639e5407e30e58d9537e17fca3cdc7', '15ecf8ad6067f3286f70acda1f8986f3e1323c5813424a67c6ab59547a739bc9', 201, '{"id": 155264517321895, "can": {"pin": true, "edit": true, "flag": false, "hide": true, "react": true, "unpin": false, "delete": true, "unhide": false, "comment": true, "makePublic": true, "makePrivate": false, "shareInChat": false, "reportIllegal": false, "addToDocuments": true, "removalNotifiesAuthor": false}, "group": {"id": 472045609247864, "name": "Planlægning af sommerfesten", "slug": "472045609247864"}, "polls": [], "title": "Hvem tager sig af hvad?", "author": {"id": 504181135021108, "name": "Karin Holm", "isBot": false, "avatar": {"large": "/api/v1/media/letter-avatars/K/5/256.png", "small": "/api/v1/media/letter-avatars/K/5/48.png", "medium": "/api/v1/media/letter-avatars/K/5/96.png"}}, "viaApp": null, "appCard": null, "excerpt": "Vi skal finde ud af telt, mad og pynt. Skriv i kommentarerne, hvad du kan tage dig af.", "bodyHtml": "<p>Vi skal finde ud af telt, mad og pynt. Skriv i kommentarerne, hvad du kan tage dig af.</p>", "bumpedAt": "2026-12-07T16:24:17.889Z", "comments": [], "editedAt": null, "isHidden": false, "isPinned": false, "isPublic": false, "broadcast": null, "createdAt": "2026-12-07T16:24:17.889Z", "permalink": "/grupper/472045609247864/opslag/155264517321895", "reactions": {"mine": null, "counts": []}, "bodyBlocks": [{"type": "paragraph", "content": [{"text": "Vi skal finde ud af telt, mad og pynt. Skriv i kommentarerne, hvad du kan tage dig af.", "type": "text"}]}], "bodyFormat": 1, "replyCount": 0, "attachments": [], "authorBadge": null, "isAnonymous": false, "publishedAt": "2026-12-07T16:24:17.889Z", "isBookmarked": false, "viewerLastSeenAt": null, "authorAffiliation": null, "anonymousAuthorRef": null, "notificationsMuted": false, "unreadCommentCount": 0, "topLevelCommentCount": 0, "dismissedLinkPreviewUrl": null}', NULL, '2026-12-07 16:24:17.889365+00'),
	(972024867742770, '5caef08adb3c75da366ce12c91e2d66c', '7ff3d3b423aeb33ae17d8a7f8b46d4062a45e62e64cfc52d416e7018d2e8cd23', 201, '{"id": 142503791477855, "can": {"edit": true, "flag": false, "hide": false, "react": true, "reply": true, "delete": true, "unhide": false, "reportIllegal": false, "addToDocuments": false, "removalNotifiesAuthor": false}, "depth": 0, "state": "comment", "author": {"id": 972024867742770, "name": "Mette Jensen", "isBot": false, "avatar": {"large": "/api/v1/media/letter-avatars/M/4/256.png", "small": "/api/v1/media/letter-avatars/M/4/48.png", "medium": "/api/v1/media/letter-avatars/M/4/96.png"}}, "viaApp": null, "bodyHtml": "<p>Jeg tager pynten og laver en playliste.</p>", "editedAt": null, "isHidden": false, "parentId": null, "createdAt": "2026-12-07T16:24:17.902Z", "reactions": {"mine": null, "counts": []}, "bodyBlocks": [{"type": "paragraph", "content": [{"text": "Jeg tager pynten og laver en playliste.", "type": "text"}]}], "bodyFormat": 1, "replyCount": 0, "attachments": [], "authorBadge": null, "isAnonymous": false, "publishedAt": "2026-12-07T16:24:17.902Z", "authorAffiliation": null, "anonymousAuthorRef": null, "byAnonymousPostAuthor": false, "dismissedLinkPreviewUrl": null}', NULL, '2026-12-07 16:24:17.902622+00'),
	(504181135021108, 'bcc409ba930659903e35832cdf6026cc', 'e8254cb95c2f59a23e2fe772c51f2e0749febb873810f9822e640c2b7f325ad7', 201, '{"id": 375111323407613, "can": {"pin": true, "edit": true, "flag": false, "hide": true, "react": true, "unpin": false, "delete": true, "unhide": false, "comment": true, "makePublic": true, "makePrivate": false, "shareInChat": false, "reportIllegal": false, "addToDocuments": true, "removalNotifiesAuthor": false}, "group": {"id": 900194175677628, "name": "Digitale frivillige", "slug": "900194175677628"}, "polls": [], "title": null, "author": {"id": 504181135021108, "name": "Karin Holm", "isBot": false, "avatar": {"large": "/api/v1/media/letter-avatars/K/5/256.png", "small": "/api/v1/media/letter-avatars/K/5/48.png", "medium": "/api/v1/media/letter-avatars/K/5/96.png"}}, "viaApp": null, "appCard": null, "excerpt": "Husk: når et medlem ringer og ikke kan logge ind, så spørg først, om de har opdateret appen. Det løser problemet i ni ud af ti tilfælde.", "bodyHtml": "<p>Husk: når et medlem ringer og ikke kan logge ind, så spørg først, om de har opdateret appen. Det løser problemet i ni ud af ti tilfælde.</p>", "bumpedAt": "2026-12-07T16:24:17.926Z", "comments": [], "editedAt": null, "isHidden": false, "isPinned": false, "isPublic": false, "broadcast": null, "createdAt": "2026-12-07T16:24:17.926Z", "permalink": "/grupper/900194175677628/opslag/375111323407613", "reactions": {"mine": null, "counts": []}, "bodyBlocks": [{"type": "paragraph", "content": [{"text": "Husk: når et medlem ringer og ikke kan logge ind, så spørg først, om de har opdateret appen. Det løser problemet i ni ud af ti tilfælde.", "type": "text"}]}], "bodyFormat": 1, "replyCount": 0, "attachments": [], "authorBadge": null, "isAnonymous": false, "publishedAt": "2026-12-07T16:24:17.926Z", "isBookmarked": false, "viewerLastSeenAt": null, "authorAffiliation": null, "anonymousAuthorRef": null, "notificationsMuted": false, "unreadCommentCount": 0, "topLevelCommentCount": 0, "dismissedLinkPreviewUrl": null}', NULL, '2026-12-07 16:24:17.926945+00'),
	(815535209342132, 'c09ef06af031d0870cef332e300cb344', '4f0fe849989cc1863c9e2a9fcf0d52273d8819319f5248c9e38438783a3623b5', 201, '{"id": 516738446071002, "can": {"pin": true, "edit": true, "flag": false, "hide": true, "react": true, "unpin": false, "delete": true, "unhide": false, "comment": true, "makePublic": false, "makePrivate": false, "shareInChat": false, "reportIllegal": false, "addToDocuments": true, "removalNotifiesAuthor": false}, "group": {"id": 223244206818538, "name": "Fuglekiggere på Amager", "slug": "223244206818538"}, "polls": [], "title": "Tur til Kalvebod Fælled", "author": {"id": 815535209342132, "name": "Søren Madsen", "isBot": false, "avatar": {"large": "/api/v1/media/letter-avatars/S/10/256.png", "small": "/api/v1/media/letter-avatars/S/10/48.png", "medium": "/api/v1/media/letter-avatars/S/10/96.png"}}, "viaApp": null, "appCard": null, "excerpt": "Vi så både rørhøg og skeheje på søndagens tur. Næste tur bliver i maj — følg med her.", "bodyHtml": "<p>Vi så både rørhøg og skeheje på søndagens tur. Næste tur bliver i maj — følg med her.</p>", "bumpedAt": "2026-12-07T16:24:17.967Z", "comments": [], "editedAt": null, "isHidden": false, "isPinned": false, "isPublic": false, "broadcast": null, "createdAt": "2026-12-07T16:24:17.967Z", "permalink": "/grupper/223244206818538/opslag/516738446071002", "reactions": {"mine": null, "counts": []}, "bodyBlocks": [{"type": "paragraph", "content": [{"text": "Vi så både rørhøg og skeheje på søndagens tur. Næste tur bliver i maj — følg med her.", "type": "text"}]}], "bodyFormat": 1, "replyCount": 0, "attachments": [], "authorBadge": null, "isAnonymous": false, "publishedAt": "2026-12-07T16:24:17.967Z", "isBookmarked": false, "viewerLastSeenAt": null, "authorAffiliation": null, "anonymousAuthorRef": null, "notificationsMuted": false, "unreadCommentCount": 0, "topLevelCommentCount": 0, "dismissedLinkPreviewUrl": null}', NULL, '2026-12-07 16:24:17.967081+00'),
	(253696987362463, '76f340501375330be0380789d39a0183', 'e0caccbc868506a820dd8634114d737a0b6f8e5abed2035d1a7aea795ad1d900', 201, '{"id": 375738314064962, "can": {"edit": true, "rsvp": true, "delete": true, "comment": true, "rsvpGoing": true, "manageEditors": true, "readDiscussion": true, "removeAttendees": false, "manageAttendance": false, "requestAttendance": false, "commentWithAttachment": true}, "faq": [], "muted": false, "point": null, "title": "Fælles løbetur rundt om Damhussøen", "endsAt": "2026-12-11T10:30:00.000Z", "groups": [{"id": 192228932138207, "name": "Løbeklubben Valby", "slug": "192228932138207"}], "listed": false, "myRsvp": null, "series": null, "address": null, "editors": [], "capacity": null, "coverUrl": null, "isPublic": false, "location": "Damhuskroen, Roskildevej 339, 2610 Rødovre", "startsAt": "2026-12-11T09:00:00.000Z", "createdAt": "2026-12-07T16:24:17.994Z", "createdBy": {"id": 253696987362463, "name": "Ole Pedersen", "isBot": false, "avatar": {"large": "/api/v1/media/letter-avatars/O/0/256.png", "small": "/api/v1/media/letter-avatars/O/0/48.png", "medium": "/api/v1/media/letter-avatars/O/0/96.png"}}, "groupless": false, "hostGroup": null, "isPrivate": false, "postCount": 0, "inviteOnly": false, "openSignup": false, "description": "Vi løber i roligt tempo, ca. 5 km. Mødested ved Damhuskroen.", "locationUrl": null, "rsvpSummary": {"goingCount": 0, "notGoingCount": 0, "interestedCount": 0}, "signupGroup": null, "commentCount": 0, "goingAvatars": [], "coverUploadId": null, "viewerRemoved": false, "coverSquareUrl": null, "descriptionHtml": "<p>Vi løber i roligt tempo, ca. 5 km. Mødested ved Damhuskroen.</p>", "requestQuestion": null, "coverSquareUrl2x": null, "descriptionBlocks": [{"type": "paragraph", "content": [{"text": "Vi løber i roligt tempo, ca. 5 km. Mødested ved Damhuskroen.", "type": "text"}]}], "discussionGroupId": 192228932138207, "isPubliclyVisible": true, "myAttendanceRequest": null, "pendingRequestCount": null}', NULL, '2026-12-07 16:24:17.994777+00'),
	(604834873181411, '8c0a602d67a1914c1c1a275e7b00560c', 'b87e66f01d6b14f9069b5c8e31df2b089402d8ffd8abb2ca6f6db45f0bee650d', 201, '{"id": 563481085654112, "can": {"edit": true, "rsvp": true, "delete": true, "comment": true, "rsvpGoing": true, "manageEditors": true, "readDiscussion": true, "removeAttendees": false, "manageAttendance": false, "requestAttendance": false, "commentWithAttachment": true}, "faq": [], "muted": false, "point": null, "title": "Strik og kaffe", "endsAt": "2026-12-15T20:00:00.000Z", "groups": [{"id": 415331869799554, "name": "Strikkecafé i Aarhus", "slug": "415331869799554"}], "listed": false, "myRsvp": null, "series": null, "address": null, "editors": [], "capacity": null, "coverUrl": null, "isPublic": false, "location": "Dokk1, Hack Kampmanns Plads 2, 8000 Aarhus C", "startsAt": "2026-12-15T18:00:00.000Z", "createdAt": "2026-12-07T16:24:18.171Z", "createdBy": {"id": 604834873181411, "name": "Anne Larsen", "isBot": false, "avatar": {"large": "/api/v1/media/letter-avatars/A/5/256.png", "small": "/api/v1/media/letter-avatars/A/5/48.png", "medium": "/api/v1/media/letter-avatars/A/5/96.png"}}, "groupless": false, "hostGroup": null, "isPrivate": false, "postCount": 0, "inviteOnly": false, "openSignup": false, "description": "Vores faste tirsdagsaften. Kaffen er gratis, kagen koster 10 kr.", "locationUrl": null, "rsvpSummary": {"goingCount": 0, "notGoingCount": 0, "interestedCount": 0}, "signupGroup": null, "commentCount": 0, "goingAvatars": [], "coverUploadId": null, "viewerRemoved": false, "coverSquareUrl": null, "descriptionHtml": "<p>Vores faste tirsdagsaften. Kaffen er gratis, kagen koster 10 kr.</p>", "requestQuestion": null, "coverSquareUrl2x": null, "descriptionBlocks": [{"type": "paragraph", "content": [{"text": "Vores faste tirsdagsaften. Kaffen er gratis, kagen koster 10 kr.", "type": "text"}]}], "discussionGroupId": 415331869799554, "isPubliclyVisible": true, "myAttendanceRequest": null, "pendingRequestCount": null}', NULL, '2026-12-07 16:24:18.171201+00'),
	(699666696811555, 'faf024f6ceb23d2b0d4e906ec9b4eae9', '11c48cf4a5a58ab1b8dde133e482667d0a412fba6da3ef0136ced9e320261d7a', 201, '{"c": 733156448707822, "enc": "dm1.7lOiP3ktXR27spjspzTkIjBPo7y-JzCnMabB6XsNaBD4Vub9k25V9nRveuW-9njsbNbM-T0oAo0YVwgVCmyehylIOn9aOvbE1AhORSsVA_6J-JgqeYwtIkz2_HgbrU4SQ-Jy_QEehOWcgZouitGV9Kp97x_UyQftiZd7o6Pp3vwsx-QIZf21jTnjI7Ay4na0DhiwxdVXXiE89cH7i-m5iItZjrMMPIX6ymDdPJvW1IRRxEaork65vhzE5GWn-K1W3kr-ASSLkUkumQdyDCu_t4w3gQLXvI2jS_UkHk5PPDmfGqAcsPlNvQNUF1QTfTvOJWOufMim55iNQubfI8TQImU_qy_0cdABGe5RRYO5-tOyyoy1IqpAXLb7dSWHYI-nhnBWNfMDrQ6u2r_6VcsDCEcLmhmAtbuV8ZN3fHZmPZft0phUQQP91uz7UmrhtScBAoBwKixGRRhdm5XUsFbVMY5aYaR6VpMOWUYVRcAJOb2dBDmolmjw2KHDyfREwJDW8GfpHilWcXnTjKWA4MMeOgCH9cGP4AHsH3jaLDn1n0d988IMOjb2LchOj2wxdbF1EpK5W3El1yUA5Ao0BUIH-lpR63OwnlnHuxjSZxV-MiljWm6VhoglDBOXo7EhoY-9dTyp-lRJ_GX0umMPG6BTqFVwxaQNVzB479efCd3sjyj62RgrB60Xk3v2NI7qB47k_KzjUu4jXaPjrbkAjRdu8vJHdTUEhFdBQvYEgicqUHQygiTvAtgfmpm4lVBVFRXoLukK8AOI6aUngYzkbXdqqIzjfIPFWqd-bbWpMTVQpaYSh3LwGcbwFs1wRYkYtlF6cYcTSaNIyupdEgVEVJgyJGASlRKjoICpmcqBc8dCcq0jqp5mxEI7mvCv2J2NEXse_rG9n_Mrx3HW96hmjcfTSLPdYe3Hb1_6Pd_BZeWSILtcYKLyiGaEYubOCzFT9Z-3r2rvNcMELImlIxL2Bpvmn7YJ7egljoGv7wuHfdlhoPfXi1uVD_lb28ZjFxQqlqmPbTNwar6gxKIJHRGRHqI-2B4yUIhMa6zmFcC_sJUeJVIX0vsJqyo5V8yAhe4GugkOo37uMGEN1Tmhv0o0Grm4pYvM_MCWhXdgcYRSBC-jd1g0XgBaXU7JEktUDo_Bc5-NM2svFBt3I28P_PtNMxTuN7QCVPm_YAuO-NguSdtyruyBgn9M3BtcJj9shq0NHt9ua6AQXM1pVcV9gaBhOeujvr6lC9Be6IMjg3UjQhGWveRoK0e8ok_HP7VV95dsKdLXe0tShQ0-UmS7nQAZer1EJq7056VxMsQfS7XxPALQl7B4zFFBzd4yCwysv8UOcNjQY9HUKZnTfIg7IdBUeJd92QiAYJDpZ8YclKxWNx1li7zBBLMk1yZBOwrw7FGWoNdMV4-6HqXWV5XHK46Vl8J5ggUkCH_5fNkXpjYM8XQOE6T2cMWMD4iF38zJH6gbVzAgvaxjkmgd8kUKQzsog_Blv1_2BIW6Sz0dXx_NZ4FSmmYRoz0KbTHliNGSjtxN-WImZ5i3nFfVhttE1o-N86H1J0V6AYhZ3swIiJYnj9No2MUzGS8thpWOuIiX_S-DiiSb85d9g2oFBXXiso7MFPVk4auLo_E9WLY6WvtCgudPIPFFBJ_Gwbvbb0UwRe7TIhUfH-KSDkQyLq-PxqE7Wc8HaQ_xbzkH0hWFI5MR87zSaCjpzwLDnh9ByFg-BJcxsMkk-yazsRpO7XO3P-gv2PyLGOThBtV2qDVSbm1muMpK9NQwM_lnuaZWjRPr2zH8GOrFtdDXmZJSeczP5nQtFultKtSDdw3C090dYJnMNB-9_43hqH-Ufd2UDQwi7dsUnqoMx1KM5rRn0VRFC8gPBlgXHVnCNDsMwGdQWarxotffHkixsXQsD58zcB9TkvY3LwNy_8ycexVh4vjbb-EsDm8jVG2JGMnkUqSWiLqQSiA4QbKLsrkn8aQCIoiDrr_lUfQoUnLIkrKfyyGBEYxsV0wrwTzSieI9gW-klg4UPLz62NB2Z_6La-3JnRdBQtjzZCgS6TiZHuFJhxa7KkBzdps_nxFj9ayYNHJQ382aBMIZdG-kcyu1tVWcaZ4ekJltXgrFz__m2UZmD1ZRTzDCLQ-gx5YpBMs1FwlJtTegN0pKS7UW2YaX9ABhzeEHUhopixIeORJobpTvst9mZS-x1JsT-nFVgrQCcd2gYYa7-wwGc5-bWAq7auMzGPavZ16Dx51174eTCw6rUy2rhKo1WdKOkIsTOcuxwlwbVwOXwL8KTd6gaJIKfMRVDnhN9ql_LpBcz85dT8tkj-44LSqAj8sK9gpFK-n9Ew7nCpdwzWsxs_NzI3mzL_Ie3I4oqWzCf80SJRPapbw6RAPTEiLmA7V3LEViI8146LKD71SSNvAv3926Kmv0J_GZdRZFpT4xtshzCr1CP4aRwwonB4-l6QFoK8npEJtqhndIQLOWbpgy7tVwdePNL8Tscygj7u2LdwRrw-M1MUtdLxvhr93A94Bp5iDFpPjCfK7Xc5JEdbsWrH5RJfki7QOIzR38cG5AXu5fxrhNc2IUXpjRZ24W9bi-a2jwpBBylK5RTDNUcxxj6xXmnJL5oR2jBr8rA9tSrQ9hagg6QfsEuhwts2shg0OPhvvpe1EDypSLK9qJ42RkPcPNmbRk_OlOVfkMcJsPPizMD_j226Rb12nuKupCD6VR-CbyZ2L-jcFOkvowXDcfINdEGZHCJ4qKrbTwVEAKc9SbAGJ_CmDCQwYGlFaXq2vtRjeYpLe0UA4BVn2Sg1C3S3X_QPFpz5iUFxztpdZbu6o5G2vNCanRFVlcTG-EQPKJ1SmupSIR_SedLduLhQaG6VA4rEd6Qr4WyE6rEOJ0QM6SB35V1mW5UHGRgMI3hAbZmKRovBVbJ_ntcut2vmL-gnLEz-Ct3OA1quunF48_TyrS9CWaFJDXexrISJIWS1CuEjh7j6geaEBoCc8BZJ-WndhsFSpgLkIFDgRzVAbOLNfcW1f5dV4WEdtm8OF8vsSvyx0cPIYZmaIkrK1At_u1eEQjsSOdXcm-teOr2zIEpdaXcJ7JHfmNieT8B9Z6LUjE9HW66AI2a9ytTuYDR39SqwtS80KIb2RZeDohmIBf4LHAKlmt5U61WB_0J-EgtTSCHy_E0Dv8KzB3xKsGtnvn0Muz8XN1d9bE97dYw5_dJGPNLHqxFtViitsCJ55Y5CgFbI0PSnqH0wrlalRlqd9s2kyhGnS8ot7jBOBxm26WXOKPPw3XL8V9XBVAT9Z3_tLy53SoWqOexFZVpXKBMv0yj01vkHuwwEz2NdGJ4iRIEejSI7WSx5BEuCQW4AN11Nrwbt6x3y3nF8lE84AbrPfHORW4O3vZZBmcrj0VGcoRcVtbnhtWuiDf_HQI0Rah_M9hy8zghWnbKyeR11aC3Xe2l2HFLIgCPgZxj-CyUYJ5F_6X8cZdCeheDBjDZBPHpeKU3CG9h7Ch7nKqJT4-n7HM1wb9ewEeiyTXGWKoDm13kZA7aZS7IFWunLfcj_lZTiD_7P1UWFzrra-jQbfeSS0zM-o9vuCOcNgM7oCNmimbi3yrF85gtZ3vDp0n_0fAGzSNXwsNKbhevdAXu4xYlTO1zgVXcJtGpeO7N0NxY6d43dyqMD-AWIgWX5PSvy12i1vLn_SpdCbGjkwQZse5GkXwFy0BS8g_KXVYZK44WMpgf74jxTZjmVuj1bFzQz_EqxKDSI3cAkgb-t3TEuivQv-qpZ1U1pEXaDdGwMbp-QDLP7ZWeuQCGhWelelVpaT7vk9STKEJPttrAvOgTFrdOs4GHgidqClP0Mjl2dWH_04hKJqPEEvYjJy37EDOj2JqswjH3Uki8Q4Bw9jQFHk2oATRcHE-PbA3iofAY2-o_bmsuKIvQnqjJL8MbqHby5oXI9IKE1A33RyTs_y7-hZoui2Vfh_EENHvo9h4sZFNFOaO2IXajrQegRuWX6sSUWDUN26my9JjbZ0ws4FMkGWzh6-KW74EYr_669m0G59wEd3bwp9jZ-s_LTyxmUoi8vUjdv-Dn2WIbWI5ZBDPmGGTFJ46Oi2ppWJm1qkWNCHu1zPD-oB3cPb-hfq_7XkojswQFYtX5BMjdJnk-3cwrJQ74IGHc_qZyExCUzyu0aTrdTMjiB6r0ONH7M2DuuZgAAtD"}', NULL, '2026-12-07 16:24:18.283148+00'),
	(972024867742770, 'e10a5aa8a2a2a3e0a05eff73a5526eb4', '701249e0e9868b7ffb206ee7cf04786739eb72007b8c4ba9e883ee3d44611a1d', 201, '{"c": 733156448707822, "enc": "dm1.iwFn3CZpfIQJUbFr-rTQnG4zWHKOqlTdGqBUtVBMuP9Cos0r_v4kMUABMWrxj3I0F5F8GEJvFopgwH20WU2LvERO8c1j2Lvn5ggbk4ps6hG9Emuyt30OXz_WwRjFR0IHj8VrxJEm7VJTtndD0UTdiQ3jiGl83efE9rnj9mTTXfHQ-af-6LkidkHn5RL8s6sekVOFkHYqRWqvmNtmmhcVF1LvV71I9aMXxIq89I7lIaxC3z33-hsItXvpLDsAE0D9hYQbAuqOFNpS7jekTOjJjhzB3NYFRMQDeaPHLoksxJ81W3-B_RVDLFjYaHb8u36hBUkqWZVQmeEYlnuMP0qeCPFFEX2qBSvyV9BSRdtKe-grpVjcC6lGlnz5UL5T0QFrh5bf-Ag_JcBSU_jPCod0CkUyLsvHvihtG4VL4j10srXat1lRsLqVTmNkCk2RZvcmutUaJUmFavN9Z874dMQfkL1uz2xuBC4FEqonwigS4TuKIyY6AO2Lw0hz4JeyQlyFUg9s4dr_wZzwKDJJmyuJKQDL3SiH63PdNObMiGQuFLOekxFv38jIFaxRB7wr353Vw0HS1gfzmqDMUAkRAYTBxyVme8KsTvEr06PqcUzmnXxdD8qFC19Q9Ks-MMiSKbS6z1O7xr-qZVb0OFitNO5Y8AWhusjBsROQgSpCVoRxsJPVW5ggZhubTIVIqTJJiV5yyDoVdv64s-1kik_VfcFqPSf3HXUPjQHjcyuXhG5QuHWzOQqlvgFKE8F4PJOotnuWJKxYKCl4Zhoa3P1MUKI_dfASh6SPP47JzSW003NVztsq2eIyNDOCrD6JH5MpNY0Fw5VZRNYHcLyzK2NtiuGZhGSi1l8VJLlb797iN0XRoGBwbBgpkw1-XHZcBQXDyO3wU2x52A2C6T-eASFax0mMkU-dAz-1zm548o5qu8JuTlK2qs5NBO7rdftswVpYyPWKXHO-k24poHeV98TiUcstmwnOOsAeQ6ccEGxHcyi0p5_Zb5P7uJC4R5Td064dC9gn9Ux1qSkDw7YU_OZwS_piljJ5GuBCdftdOiqhNbzxwfDw54UoQRifGRbfgO37m9ar_zCJuVCwaDeCyYPzScIRHFUz4mtnWSJiUXqCth7xTAgHeOEPk06WDzjwdR2khUgERP9ZlcqHD_clj70Mj8PaNwKG9cieWZbFDpg0FELwsHngJzpU_mSWwbsMnFmgRTcW-eroxFIpixQaIUo_j_T1rtoL1XqiZlijmO0V3b4ah0pS3uoVMsR0odmlr-WcMeI16zvt__ODFIZWHQ5bR2_sp7KpCDyynZJBSfmiKVsuHm6XX4Gt1Qo-TWTwRzgFQ0YxGUA3z05ggKU8RnClTy5JK_66FF6o"}', NULL, '2026-12-07 16:24:18.330628+00'),
	(699666696811555, 'a874e5a790783f33bf94e01cd955f156', '9e64deb5a3b4e13b4ea3ecfb14359e7172c69cd449f89f10f74391417cd7ff84', 201, '{"c": 733156448707822, "enc": "dm1.s94n5_AZJ1QXFjVfMo_AGJc40B9l4jFJMEuvJb3r-UPCQdAxzvAFH8NFspZcM0pCbKXi3y4mb3nQ_bQgKAJnIKhHXPoR3UVAxuuM6bA0rTe3LsnXJFdowYPkN2qMmaFjg3dseacnGDcioG9Mduiddj9vQuvE7cT8NeagDDsWuzL1AhVAfQYZneuWsX9yjYWwoeM5zw7HOScrx6lVkLzakrhh6wB0NwN--mvG-0IRVg0BgKlBrdoWvrp0WNNPX70M3OCxiyaAMno8oi5zroPa-7nhUxLMEVULTHBhWsdL29zC1DsCQ9KLyjRCUTEihUg0obPfRGYl_UmSvxi90PbvUtLTVgL27j0tpShfuGZQOgxegCN1aviiVLm_KjulcvBgjuGPk7mog6fDVr5HwFCzsWD4sWSBzM_iKJvMb9Q8p3PukSaj-XyQUtBPGaL4Qtt4uJ54XMVMHVNw5OaY1nGe2p8aQ_9yyane3oOcQIiuDxaNKTLVMojVt0E-Jw9gV9wYdTSvI0wCzUznlnX7VgQ-WP1Mt805_NtkDO_4wvnQfX9tLaYGOTxlq39B1FTtSvOLse7i_BV9xPvlp0LdQ1o3Rc4ApIPxKxn_yEmEq_t0bOlGlpVNnIuN4zWSQ665XD-a5BPARkOZ8-3twecJLTiBl9o4AiMRTVIb7IlZDszaQ4Jx1uMS9ay2uM1du2Mh18w5GQo6Y55fW95ivQvY1oFkZM26BF840HB7sCU44iSsHxZHzRflnd4Y_j01ortc5-Iam87FHOZ_8kOGz5-rDUq673GOjRPgX4kxHOc2rF9PBEkH_p7N0wmMdVOQi0weppoECSw4lK6Db2XegolZ_0bxSs30IatJMSl6EcGyypNbbuusytCxhdzqN01Hzy_g3L4DGJQCdmHx24TMcCeeTcfG16JWurdRTq4T1OM_8PEq3RsxSkKgaDfbxUEzbY8v6JaUPiL8kUWIv5ez931zSz-s7J80j0n9aXoMBpv6GLaddjU2ddjcZl6zZuWwxNrrZI7IQD6tu4fK7yjcemW29YhP1pAF94-5y37J4XiUW8ChaqvfpfNXgbCf4fjSfydiWox18RvscVZ3VllKtKaGduVGskxecouxnWuHJ7GPzAKyVEaQF2G47zU5Fb31s0j-Mn1bV4BtGuZA5oRDAEKiiWW1885d09qq7Y12Syoseji-5zE1G0v3RV4fF84GNliOo-0uR4yjzEK3g5cl8xRGOrG61BGjo9k6BdK6GtkJkn0WwnumKCJqfisqq4wTmCXiyMOeEuaqrIkf80T84oDjOTbK4UTqR0R1EzOUEcDlS-sXC5a5LaWlxzfP"}', NULL, '2026-12-07 16:24:18.354443+00'),
	(504181135021108, '659c696aa01e4e4b768a0f3df9207bdd', '2f1165ffa2de1f6772c6eb106bac1adfa881c7e529b13a8998db3bd4360b4f9a', 201, '{"c": 870885599147249, "enc": "dm1.laHvpK7-uC5CDU-aT8Xy2-_9i8u5bNYyrDYKXmBihE2Pq5iEmHq5hTecxtqS2t6hQas2iG4xRDMOa6G-baZLSWZL_oWn-DInWHboGO2s6mkdg-P3pIzTfGFd2TK0ClUColWMu4PbPcARa3z5KFcuT2VLOS6vXNk7a8IMSdZeEV8QLZ97Us4ZRmoqbMieR8CKsWDK_RaAiladmgAswDBWHofNYlkVXd-ututGPrYv5P1yS83F2E-AnLVxZ3eGnY-h-6xjss1q_ukaCT3MarIkarylJz6Mkc5SZabrssFh5eIQCacjfqNZ7Vriyp15MXwkaqXAyzb_I2tK7-HZKY1Rk9eGysr8awcMZ2JL7zeoBFiI3e2zyfkq-nxvItVeKwyyARnr42_9GBTRMXw7DRDR7XSG-Jc5irUD1aBGo4dcXZLKYo6eJB0evnOMaM6l8nfSWlLvMUEVrLjdpvx1b8dCl1BdhUEF3z2JRnkKyLU1WuAqGwC9AlSdAtCN--tmQffaIh8HKzwnCKoMysy25DlfOoAhzxJcwewQf0TjjpR8BoDCAMR9yTboVHR3Jam6yct-y9rCfp3ixSiAg0Rf3FtUW_6ksCMavt7uz6nT3HB-8CB6rMjOsrnlQjDYsmPjiw3jnpZd7X8VGP7Se7xMRBdO2BFIeaJDs10syiXTBffw_NQya6f8ZqZlynU710faQB-RALFdu2tOIKAiGAiCvZ09a2y4zq7FD1eBor6izKaxVwryo1TZCGw4WGZDK5Wxy1MwTQCJULcNq_MAov9g4ytFnqjum3ZMq7FfZ79crUAWPEHrQqvwODIWgwj9EBHGa3BBkn49WaMXFsCgPw5C_1qFZBXStO_i8zthXCcK2HMUtgTOGBVr3jFXLuuDWjCVTr0FBIhnk9FMGdP5NJ63ahzaQtB7vrcQO8DzOtfWOqo2ccPlgG48ZP6fktt0prDwF9K-04aNbbBDCPiDxZ_DnKqywq6ydqVi_LYeJg65mbUBsliAPfXveJ0O4cdSBIudSdUN9chamZJSB4vh8FWqhZ8-BMfS_QVdCsqhbnERaUTySzTCRNVyMOi9yAnAd9lX7yk6DupudDxqTebKiyrqpvtsQ0hVLbZufsZ-aU3kRWagBOYyjED9OXF1l1-ehCF1NbkaIT8uu5CAly-KeGc8RuvJ6hhsODITQgC49d3FzHRzZ7Op_7_wZb3B1rFv3uFqjHCsMjLOxEH8doG_IF29uHuwQELG6nMJ43dWgibUY19RWjjVRAPdZXzECEQl86F8vYp5rFIWuQ1GcFWN0gw1TTtfN7_n1SGQGKBtjapF6mv6X8tm14TfBgBEQJRrFiN-vxbjXKJBH-pQXhYbH6NBQxm7tNVCnLxvPEP03snEty932wJAO6szOwsl96Ye_e0bCr7i9i6alz7BYq7V69PkLHnJB0iqsapjWzxC-79Ih73-9dEZ0s15tRX1p6v2MSuBROsoBr-afZ2kfMMh6dvm_4Zk3cMuqQrn_PikPYi92cSRFNMiTODraDo8LCZ_xAhN14IS5l6xbQ7D4gg8mssG78TVmb4TBTDeFtT0euR8LBdd-oi75-UWyhvAtTUH_pD1oPufd7AnF7G55872r61HOmAzF5k2NHtorFdnkRDSdhsh07ROQTAgJ_NZorpQW_jL4gnpAstcjnUx67uXFo2Lln2m77DiA3-X7Z8Ef8wqloqOfJEDywNW7lj7vZuFS0B8Oq2VUHPoDm_g8Z4JBWHWmrK5dgyTQiDjlf-utpgQEMPY3tyAW-s5sShx8FWqq5AgEtKLtGO_n4CmEbyYOFa8J7O-VAdZwbETsbedWN97d--rCQMv-vHqzMnPPDmdP1-0W_d-SWJtLVWZdAPF4nzaQz63ncwgJaMZxHphujCmBSifH21lTJnXktLmzs7eQq58rNcoZ9TgFUicd8Oej35sngjCCD8i-6T_CTCPus2QFP9RI_XxquXAgvDw_VB9_ccv9FfS2UIdeeOkn09KTJSNI45jsW9zVgm-EMTi0Y4u3vqVQgeIkKgyGwJn99F2olguEhvPk7kb6U9h5O_PQ_wMYSztzsNIqVPIk0H_By4zPINuJFrrbEnUZTezkHn-3MhopkrdXnv6-O70eRIA_iKRAd7uqdEHIH_Y3BCr3AB6HAbPzuVxbBJuTTHwZgBS41iWqLm2XP8DMMnQi2-lW5HE-KFrv5fq1F801BAdt1G8L8oyh6ppP58ZnD1vfdEAkVgDIarbSxcqUIwRKTJK5irSUvzPw5wDbXy59nKfoxUhn65GOxm-H0XISQLXvi2dt7JXqrQlDQw4MY883wvmxe9oKOdGs5qwi6mZlOv9J7qclXeGr8iW6fsc8aTn70b09yr4eLXkIfvPgRWEJw-m2OOCzDSI6Gg-mY8RZKNXSTZe-deozBcbtrOrIs1DyF2mDWz9CTTgIPgCxiQU3YlNx1gkaUKMk-skSCzH45ID5P_hcD4ZuKSH7GzbI06JRI1XRYoD4UTR5224whPtnMeWI7HPTmIz8wOCRltvRMK8WQVb2rBRa9m9g9dpe6j7Z7qXIE5yvUI9_ujhfjsO4jaUN6J4J_cAQNqaPG8ji4rEj5IGxSRKyeEasulrJtx2KZk75i5R2jPyDWUzZbiMb3qPtYfW6LJ1NIzuL4b02OmC6htlxucgoi0Oy20VzxOYUNB7cRmApxdeC-Tg7Mjvgl2-KNk8WLAz4ZqNt9q7bmMt8cm8Tf_E13YPS-DgSpUWu7UK59M7_R2TrBuO19GBH8Lzm1gzWsIc7UabmxpDUXlNyaSqjdNPDG6rmXep8D3F7UeFRseK_zc3vwGB92K_yip58UmsBK4Dgik9POCGdKuV7Wx5FqG-XiUuW5BVazan3jpcFKzh1vNcufHWM0obb6MnhA4JtLR71HbjZWnEsIPoua8Mn_Umzq1aEdFJel6RGwqjqRqaZfmSB0NJsNj3KtBO2Pm5Qb-ZKlyN3oxLKZlfpaHurC7B_xmUXlr6N__Y6w9gvbEwgRtWas5u-AoRXAjCOidHq3X0HBWhj0Gqs1OIb2kKNVll9TiwN2ye3xWnRXMsIsJRsN03jhEfCR63bN6OA18PlZwc3Q889276Cb17IDONpmGf1xUqas0B7EV528r8hI5hzw-Pmn96CD5WfbLlJW-oJ8Ntl9xyAPq-YOSrG4rJTgApBbTWUYwJ46xIZuUPBHHfGa6tKkVOw3fL1s_j7b1zodwQXdlPqnU6HzXYsr0d3bTkdaXS7yM6XfVgieEb8FgGierTniLdJh1PW48YorkrCVBZOO9TMldO9iEBsw_OuwRXGjohxEienAJtkFW8rX7M5VFY8H07Bvc3Ph4hxW33xc5tbbQU3q4yGpNpBGHH2pAqNbrFs-SQnFaOI1AbgwsB7iSlxHkHz6AVMCKUXQuVM_StEuG4cp-V2239aO6ugFMohSZkNsfjBRTHlcCBT-tl5q4-57aCYihGcnFsuSSNJzpWzk1xLWBZat1yEgeM2ilZBVwkFvj6HqfL3wxCu2hKx9u68HPJCDM2hlzf02tBjKKvndCbSGy5OmVwSAtsdsb6W-YLZjdRLQJ8MSp89WH7YjaaQSza6GuC26Rbr4cd48H646LqVFpUbb-9t0pao7cUPRM1XC8T5HF13DTFpcVQlzrHXcpCkUiPE3-3jLK0zD-_jBFSF56PmEFVqA16Le-MkO3jxSKKj5k3ff5Lb-7E-UcICHXm26vzyH16RkjPY462CO480RCaSWiDHXLshL2drlPAWDUhdYQ_tpmCnHQ4zP48PNQ3RjEtO9mHI9N_37vcfCCp-UtCmeJE_8aUq7m6xnRRMScRqp103ap2FLDtGiclQxt5t1r7OKkf4SToij8reYsbzVRm9avl5B82n3uvScXVR15Iuepw7_Nh2i19MlWDPLpAPLNACBKUrtHMThmkx7I9vA_F5RGp67SoCYCJdwXgQMlCKkXd7uLM541fzidMEMTfaoGzNWkaR-igWHOJwjZH3sGXLrnHE_tWa4rxLxYqQQg43_L3W1G8YOibtkZ4WSw1pRCZqLNb-18lZrUoK7rhVT1eceYB5t4ACKFly3RIL6zF5OOQRQN02GUBk6lyll_XS9jcl1aaNEwvRWy1Usig54C76n_G8bbltNKWbnl9_Z0mRCLHt0TMG1Tmo9N2VaWhu2O_lqjGkQ2yb5LUGSthDyPOfnqPCApimII1QWbaf1vgHIpW5jFRXk4JBX0pA6O6W7M1sXIDVf6lGKca4JLI5OECkGPnjlS8o485bUMPE4U5mWGPiCFGQ2ddlh4Cv_bpPOFY57P2TNyLvuTqPcJW1t6o5lquHCH9BBUodFFf_y1kLXmWq9M13Vs4O301CDmGL02p_7C6arXeNcPwsXoXgbznYu4joqv-C1218aqcBbquEd6qpzAO3DSWvDu_VecBCSeZEZZwAvHBDdShFf6U6KrDcua0dzEPGaoCtk-fFtlfxLqrL1GwhUQr5LRW6WZswZgihCXkVpnAzJemazo8fiRRALWPrRRLtc_WMK4B9N7K7K4xPBDXPuny4YxKYN0VDOyQLvHzF-CthNc7cZFdswsCmNtsNCLE43YBDPQHHx99SlvynPPSSPdzuqLGW9tya5lUvIVSU9H8cNQNPRootBkLvfUzOhw8k3z5GdKOLkQ-JYdhCdpqz98KY7OXmtHjn0_J3kO5xok2cL3HfSBkbNkgHlKGH46iZX4-7cWriEMp1auxjearZjD_lV7PULdzs4s7RXTUo2HDG1kE_XsBA7nkS1yv1IRUFtcv705zDzRLoBc9P16hNhAXkDS7LZRiRZm1s2cLDSYQZhSz67AX_BDpyzLdPsrMf1pj-Fa4UMsd67ey5tjd3_yMrvVtCGdTXfrYle06HNiwvuI84oKVdk4eMQFuag3Ro-g0rawm7DhX5ujvDxkz4K0pGUGLuZa_tWm1elM4KjeWvwlUEIa17Et2WcOrEsq9eZ0gHl62b9kpey1QSlKaBRW7Lne9HGEOr9Czt8aBQzN0tV5WwKRjh_Uv9WML_dbsWWv4_kUuIbKNLrieXfhN7FyNunaxN0miKceeeJRm5f-e6Xt4y_3TaWHbuKz6RGI8X3jsoLsOTJ1gX_G12kkprTI"}', NULL, '2026-12-07 16:24:18.375669+00'),
	(815535209342132, 'a7649f6498d5a9148838047baf45e3f4', '183d5c36867d8e91d96a3c51ec3eff6e703effaab9a38071fc56dc3b13759ce7', 201, '{"c": 870885599147249, "enc": "dm1.kj8P6zYghdPcz_KpaBFwPqydn4erN57aE-a_he76JKpDvvPhdVu3KroSrQzfnpt-3pybbHr98odH8yb4-KVLOIsnA2Pjf2rE8Tab4PTHN6Loq8HIQ6vRZVsocw1Fh8bXonyZ5glHAloomR2xubnv7nvrAZuJSZzuQc4QgNOmBoCoR6HPaEVQQe_dBXndsySlgs_TsSL8BhO9m2G8ffLeXBkatjnR5aNYhWgwgCC85LM1Sx4eyZ8yTYSk-q0L2ygB98ihVvZ6WFlnPxCNk0C8ZfJfaEYDvI8gOGZ9fKWLnqSoUeGBUOGfdPNq3_pFd9qFUZ8ykYnPNPtgx2sKD2gnqSudFcJAy4QyqhCXJoDcv-Bk_iBunBftp35Bs-kAXp1dLLyctWZ5zCaudFgeSngNfPretKkvuIzj5NNSb8wvgMUGw5nEdu7G0Jh7hxVsrpHK-4KttD0iaGAV6eQNlYn4B-EQFQ8rQimocpIdpB0-nyCB0deaidv4ck598hijzxSwoo3rKT-JbWEu2wTeKlAw33saC87_IBvv8k0EHqWPCwFxsZobX5HS7rE-ZS0_49qPp2tAk-XR23q-lXbbOXPKffoVmkR9auAy1jEhxwXrOsBZCdl8BrSECxG74Xe4Cg1thu8SbSldcR1tjebnIGY9F7PrAUeXzffCHrcf4iCuaEfr5lMvxvZmeRTq8o5-49ROWwIvsAWHuTf1sxcrWZ_Gq2sDoYGVCHQ2cCLjQmYbXXSspAp3TZBlYVuU8QdqyGP2pTlcnrffWcNrIYySs0CqDokbfQaPGxNgkg-O7mfnyx49C4_ih3G6RxLSxdMX9lR3QBUUrzR96Tc6oyWIZhoRgEOyVEsx8eS4h6ABEf3cBa_OIOBK3CtIiw1ra4--0NqcGXQmQ5bs0HDOveprkeoQyK98AIzWtGgdUokBj0QkpFAINJ4fMg1Fbxi2WZjJReXlIOCaTfq9xPE5Zo5LUl6p_cciJ3zkYOZLWQm-spD4zkR8Kq9IoYnV48w2epJjhaq21_BjWIuldA4cQZx3KMBZrsfgd-CX7N_Ue87oM7J6k-iKPgAWF0ur7grDQ9m-QLkFUG623kjqUAK5RGPdi1FMQGHZs4aHDFoks0bILOD3RF_l2_x8RVxpIA5nXGeexJRa0_oL7qVJ2d-FZpc_3aqFcE4_s9C8e5m9MeOnLS01OALm3Y8NUrO2GPtyxe23Tu1rAEsFEeZLag"}', NULL, '2026-12-07 16:24:18.424692+00'),
	(972024867742770, '4cc53984067c2be10a21c8dc71f87436', '732b9ac7c0acc12d5e90a04facfdacc03b37dad338d736d9125b94ef102f41db', 201, '{"id": 142125450200167, "can": {"join": false, "move": true, "leave": true, "react": true, "invite": true, "comment": true, "moderate": true, "withdraw": false, "administer": true, "createPost": true, "readContent": true, "createSubGroup": true, "uploadDocument": true}, "name": "Kompostholdet", "slug": "142125450200167", "depth": 2, "point": null, "audience": "open", "ancestors": [{"id": 586247096632357, "name": "Haveklubben Østerbro", "slug": "586247096632357", "depth": 1}], "createdAt": "2026-12-07T16:24:20.303Z", "hiddenTabs": ["begivenheder", "medier"], "description": "Åben undergruppe: vi vender kompostbunkerne den første søndag i måneden.", "isFavourite": false, "isFollowing": false, "memberCount": 1, "parentGroup": {"id": 586247096632357, "name": "Haveklubben Østerbro", "slug": "586247096632357"}, "unreadCount": 0, "baseLocation": null, "privacyLevel": "public_group", "sidebarCards": [], "whoCanInvite": "admins", "coverImageUrl": null, "coverThumbUrl": null, "documentCount": 0, "pendingCounts": {"flags": 0, "requests": 0, "spamReports": 0}, "subGroupCount": 0, "coverSquareUrl": null, "moderationMode": "flag_mode", "coverThumbUrl2x": null, "descriptionHtml": "<p>Åben undergruppe: vi vender kompostbunkerne den første søndag i måneden.</p>", "joinRequirement": null, "welcomeGreeting": "Åben undergruppe: vi vender kompostbunkerne den første søndag i måneden.", "allowPublicPosts": true, "coverSquareUrl2x": null, "customEmojiCount": 0, "memberCountBasis": "live", "requiresApproval": false, "sharePostsInChat": false, "viewerMembership": {"role": "admin", "status": "active", "isFavourite": false, "showWelcome": false, "suspendedUntil": null, "suspensionReason": null}, "descriptionBlocks": [{"type": "paragraph", "content": [{"text": "Åben undergruppe: vi vender kompostbunkerne den første søndag i måneden.", "type": "text"}]}], "shareEventsInChat": false, "allowAnonymousPosts": false, "customEmojisEnabled": true, "applicationQuestions": [], "customEmojisWhoCanAdd": "admins_only", "documentsWhoCanUpload": "moderators_only"}', NULL, '2026-12-07 16:24:20.303761+00'),
	(972024867742770, 'c341e07325a5e8912d6a912eda23c8cd', 'c9024e3ef7b6e7e7ad458dd3dd71c7ce3423de663de37b649080c35bb3b278bf', 201, '{"id": 137785707447300, "can": {"join": false, "move": true, "leave": true, "react": true, "invite": true, "comment": true, "moderate": true, "withdraw": false, "administer": true, "createPost": true, "readContent": true, "createSubGroup": true, "uploadDocument": true}, "name": "Nøgleholdet", "slug": "137785707447300", "depth": 2, "point": null, "audience": "members_only", "ancestors": [{"id": 586247096632357, "name": "Haveklubben Østerbro", "slug": "586247096632357", "depth": 1}], "createdAt": "2026-12-07T16:24:20.346Z", "hiddenTabs": [], "description": "Kun for haveklubbens medlemmer: hvem har nøglen til redskabsskuret.", "isFavourite": false, "isFollowing": false, "memberCount": 1, "parentGroup": {"id": 586247096632357, "name": "Haveklubben Østerbro", "slug": "586247096632357"}, "unreadCount": 0, "baseLocation": null, "privacyLevel": "public_group", "sidebarCards": [], "whoCanInvite": "admins", "coverImageUrl": null, "coverThumbUrl": null, "documentCount": 0, "pendingCounts": {"flags": 0, "requests": 0, "spamReports": 0}, "subGroupCount": 0, "coverSquareUrl": null, "moderationMode": "flag_mode", "coverThumbUrl2x": null, "descriptionHtml": "<p>Kun for haveklubbens medlemmer: hvem har nøglen til redskabsskuret.</p>", "joinRequirement": null, "welcomeGreeting": "Kun for haveklubbens medlemmer: hvem har nøglen til redskabsskuret.", "allowPublicPosts": true, "coverSquareUrl2x": null, "customEmojiCount": 0, "memberCountBasis": "live", "requiresApproval": false, "sharePostsInChat": false, "viewerMembership": {"role": "admin", "status": "active", "isFavourite": false, "showWelcome": false, "suspendedUntil": null, "suspensionReason": null}, "descriptionBlocks": [{"type": "paragraph", "content": [{"text": "Kun for haveklubbens medlemmer: hvem har nøglen til redskabsskuret.", "type": "text"}]}], "shareEventsInChat": false, "allowAnonymousPosts": false, "customEmojisEnabled": true, "applicationQuestions": [], "customEmojisWhoCanAdd": "admins_only", "documentsWhoCanUpload": "moderators_only"}', NULL, '2026-12-07 16:24:20.346152+00'),
	(604834873181411, '24f2769ac52458a678974bbf92780de1', '26323048df5118d69e8cfa1cf974c7d33f34fedb3198b6d093271ab1eff18500', 201, '{"id": 987739227923484, "can": {"join": false, "move": true, "leave": true, "react": true, "invite": true, "comment": true, "moderate": true, "withdraw": false, "administer": true, "createPost": true, "readContent": true, "createSubGroup": true, "uploadDocument": true}, "name": "Nedlagt forening", "slug": "987739227923484", "depth": 1, "point": null, "audience": null, "ancestors": [], "createdAt": "2026-12-07T16:24:20.426Z", "hiddenTabs": [], "description": "Denne gruppe er nedlagt.", "isFavourite": false, "isFollowing": false, "memberCount": 1, "parentGroup": null, "unreadCount": 0, "baseLocation": null, "privacyLevel": "public_group", "sidebarCards": [], "whoCanInvite": "admins", "coverImageUrl": null, "coverThumbUrl": null, "documentCount": 0, "pendingCounts": {"flags": 0, "requests": 0, "spamReports": 0}, "subGroupCount": 0, "coverSquareUrl": null, "moderationMode": "flag_mode", "coverThumbUrl2x": null, "descriptionHtml": "<p>Denne gruppe er nedlagt.</p>", "joinRequirement": null, "welcomeGreeting": "Denne gruppe er nedlagt.", "allowPublicPosts": true, "coverSquareUrl2x": null, "customEmojiCount": 0, "memberCountBasis": "live", "requiresApproval": false, "sharePostsInChat": false, "viewerMembership": {"role": "admin", "status": "active", "isFavourite": false, "showWelcome": false, "suspendedUntil": null, "suspensionReason": null}, "descriptionBlocks": [{"type": "paragraph", "content": [{"text": "Denne gruppe er nedlagt.", "type": "text"}]}], "shareEventsInChat": false, "allowAnonymousPosts": false, "customEmojisEnabled": true, "applicationQuestions": [], "customEmojisWhoCanAdd": "admins_only", "documentsWhoCanUpload": "moderators_only"}', NULL, '2026-12-07 16:24:20.426425+00'),
	(972024867742770, 'f957250fa9bd33ef6e1527898587e715', 'bd6f37f7a9ad08c9c6c16d2a386c4fdf8d31cea5e7992e0924c71c4a51f4c490', 201, '{"id": 1, "user": {"id": 586989810046142, "name": "Ida Lund", "isBot": false, "avatar": {"large": "/api/v1/media/letter-avatars/I/7/256.png", "small": "/api/v1/media/letter-avatars/I/7/48.png", "medium": "/api/v1/media/letter-avatars/I/7/96.png"}}, "email": null, "groupId": 586247096632357, "alsoJoins": [], "createdAt": "2026-12-07T16:24:20.583Z", "invitedBy": {"id": 972024867742770, "name": "Mette Jensen", "isBot": false, "avatar": {"large": "/api/v1/media/letter-avatars/M/4/256.png", "small": "/api/v1/media/letter-avatars/M/4/48.png", "medium": "/api/v1/media/letter-avatars/M/4/96.png"}}, "lastSentAt": "2026-12-07T16:24:20.583Z"}', NULL, '2026-12-07 16:24:20.583749+00'),
	(504181135021108, '58fc3b0a8a18ed381de42d7b00a0bce5', '858802ca94b520ce8c2f1a51af90d2eb84112bb89189e31df00a37da3fab6c0f', 201, '{"id": 2, "user": {"id": 586989810046142, "name": "Ida Lund", "isBot": false, "avatar": {"large": "/api/v1/media/letter-avatars/I/7/256.png", "small": "/api/v1/media/letter-avatars/I/7/48.png", "medium": "/api/v1/media/letter-avatars/I/7/96.png"}}, "email": null, "groupId": 900194175677628, "alsoJoins": [], "createdAt": "2026-12-07T16:24:20.706Z", "invitedBy": {"id": 504181135021108, "name": "Karin Holm", "isBot": false, "avatar": {"large": "/api/v1/media/letter-avatars/K/5/256.png", "small": "/api/v1/media/letter-avatars/K/5/48.png", "medium": "/api/v1/media/letter-avatars/K/5/96.png"}}, "lastSentAt": "2026-12-07T16:24:20.706Z"}', NULL, '2026-12-07 16:24:20.70625+00'),
	(504181135021108, 'f017d20ec5f05d8120bca98c5a7c339e', '764b783cac9cace21d4d9310467b7490a8343d0261eef139fc97a3411dbc8760', 201, '{"id": 3, "user": {"id": 586989810046142, "name": "Ida Lund", "isBot": false, "avatar": {"large": "/api/v1/media/letter-avatars/I/7/256.png", "small": "/api/v1/media/letter-avatars/I/7/48.png", "medium": "/api/v1/media/letter-avatars/I/7/96.png"}}, "email": null, "groupId": 472045609247864, "alsoJoins": [], "createdAt": "2026-12-07T16:24:20.756Z", "invitedBy": {"id": 504181135021108, "name": "Karin Holm", "isBot": false, "avatar": {"large": "/api/v1/media/letter-avatars/K/5/256.png", "small": "/api/v1/media/letter-avatars/K/5/48.png", "medium": "/api/v1/media/letter-avatars/K/5/96.png"}}, "lastSentAt": "2026-12-07T16:24:20.756Z"}', NULL, '2026-12-07 16:24:20.75681+00'),
	(972024867742770, '3f47b465bfb684c73878647a7747a018', 'c990e27a6c191fb5da92dd3361a5b429537595b7d3dd1d70f81692d962c43f25', 202, '{"broadcast": {"id": 865716298851370, "group": {"id": 586247096632357, "name": "Haveklubben Østerbro", "slug": "586247096632357"}, "title": "Generalforsamling i april", "sentBy": {"id": 972024867742770, "name": "Mette Jensen", "isBot": false, "avatar": {"large": "/api/v1/media/letter-avatars/M/4/256.png", "small": "/api/v1/media/letter-avatars/M/4/48.png", "medium": "/api/v1/media/letter-avatars/M/4/96.png"}}, "status": "pending", "createdAt": "2026-12-07T16:24:20.967Z", "targetCount": 3, "bodyMarkdown": "Kære alle. Generalforsamlingen holdes i fælleshuset. Dagsordenen følger, og @[699666696811555] tager imod forslag.", "createdCount": 0}, "targetIds": [163311912076323, 142125450200167, 137785707447300]}', NULL, '2026-12-07 16:24:20.967079+00');


--
-- Data for Name: invites; Type: TABLE DATA; Schema: public; Owner: -
--

INSERT INTO public.invites (id, group_id, invited_by_id, user_id, email, token_hash, accepted_at, declined_at, created_at, updated_at) VALUES
	(1, 586247096632357, 972024867742770, 586989810046142, 'ida@theta.test', 'k1.f2e64d7e25d6c523b0fedfe2f93cdf6a25e087f226035d00ded4d1bf0ff5f22e', NULL, NULL, '2026-12-07 16:24:20.583749+00', '2026-12-07 16:24:20.587+00'),
	(2, 900194175677628, 504181135021108, 586989810046142, 'ida@theta.test', 'k1.deaeca307b60c0a222dcf40ec1412dada4cc0529d9076e7b670a2741a7fae74d', NULL, NULL, '2026-12-07 16:24:20.70625+00', '2026-12-07 16:24:20.708+00'),
	(3, 472045609247864, 504181135021108, 586989810046142, 'ida@theta.test', 'k1.355735fd3aae0dbe07832f0ded3841a2eaaf6d73f803585d98d3652905015141', NULL, NULL, '2026-12-07 16:24:20.75681+00', '2026-12-07 16:24:20.758+00');


--
-- Data for Name: legacy_ids; Type: TABLE DATA; Schema: public; Owner: -
--

INSERT INTO public.legacy_ids (entity, old_id, new_id) VALUES
	('groups', 4201, 586247096632357),
	('groups', 4202, 900194175677628),
	('groups', 4203, 472045609247864),
	('users', 4301, 972024867742770),
	('posts', 4401, 890331640390664);


--
-- Data for Name: memberships; Type: TABLE DATA; Schema: public; Owner: -
--

INSERT INTO public.memberships (id, user_id, group_id, role, status, application_answers, joined_at, last_visited_at, is_favourite, notify_on_flags, banned_until, ban_reason, created_at, updated_at, welcome_dismissed_at, menu_position, via_event_id, suspended_until, suspension_reason, source, via_group_id, invited_by_id) VALUES
	(438103274460257, 972024867742770, 586247096632357, 'admin', 'active', NULL, '2026-12-07 16:24:16.978+00', NULL, false, true, NULL, NULL, '2026-12-07 16:24:16.971312+00', '2026-12-07 16:24:16.971312+00', '2026-12-07 16:24:16.978+00', NULL, NULL, NULL, NULL, NULL, NULL, NULL),
	(618500446967003, 699666696811555, 586247096632357, 'member', 'active', NULL, '2026-12-07 16:24:17.008166+00', NULL, false, true, NULL, NULL, '2026-12-07 16:24:17.008166+00', '2026-12-07 16:24:17.008166+00', NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL),
	(924812862436435, 604834873181411, 586247096632357, 'member', 'active', NULL, '2026-12-07 16:24:17.015178+00', NULL, false, true, NULL, NULL, '2026-12-07 16:24:17.015178+00', '2026-12-07 16:24:17.015178+00', NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL),
	(498474151494702, 253696987362463, 586247096632357, 'member', 'active', NULL, '2026-12-07 16:24:17.018118+00', NULL, false, true, NULL, NULL, '2026-12-07 16:24:17.018118+00', '2026-12-07 16:24:17.018118+00', NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL),
	(116188658844864, 815535209342132, 586247096632357, 'member', 'active', NULL, '2026-12-07 16:24:17.020765+00', NULL, false, true, NULL, NULL, '2026-12-07 16:24:17.020765+00', '2026-12-07 16:24:17.020765+00', NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL),
	(954577888912477, 604834873181411, 415331869799554, 'admin', 'active', NULL, '2026-12-07 16:24:17.029+00', NULL, false, true, NULL, NULL, '2026-12-07 16:24:17.025827+00', '2026-12-07 16:24:17.025827+00', '2026-12-07 16:24:17.029+00', NULL, NULL, NULL, NULL, NULL, NULL, NULL),
	(549473470698508, 972024867742770, 415331869799554, 'member', 'active', NULL, '2026-12-07 16:24:17.044715+00', NULL, false, true, NULL, NULL, '2026-12-07 16:24:17.044715+00', '2026-12-07 16:24:17.044715+00', NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL),
	(332344159700195, 504181135021108, 415331869799554, 'member', 'active', NULL, '2026-12-07 16:24:17.047986+00', NULL, false, true, NULL, NULL, '2026-12-07 16:24:17.047986+00', '2026-12-07 16:24:17.047986+00', NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL),
	(220202023904347, 253696987362463, 192228932138207, 'admin', 'active', NULL, '2026-12-07 16:24:17.056+00', NULL, false, true, NULL, NULL, '2026-12-07 16:24:17.052847+00', '2026-12-07 16:24:17.052847+00', '2026-12-07 16:24:17.056+00', NULL, NULL, NULL, NULL, NULL, NULL, NULL),
	(133956094411915, 972024867742770, 192228932138207, 'member', 'active', NULL, '2026-12-07 16:24:17.069173+00', NULL, false, true, NULL, NULL, '2026-12-07 16:24:17.069173+00', '2026-12-07 16:24:17.069173+00', NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL),
	(867303027221704, 699666696811555, 192228932138207, 'member', 'active', NULL, '2026-12-07 16:24:17.071556+00', NULL, false, true, NULL, NULL, '2026-12-07 16:24:17.071556+00', '2026-12-07 16:24:17.071556+00', NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL),
	(118890282103943, 815535209342132, 192228932138207, 'member', 'active', NULL, '2026-12-07 16:24:17.073709+00', NULL, false, true, NULL, NULL, '2026-12-07 16:24:17.073709+00', '2026-12-07 16:24:17.073709+00', NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL),
	(965504343495725, 504181135021108, 472045609247864, 'admin', 'active', NULL, '2026-12-07 16:24:17.08+00', NULL, false, true, NULL, NULL, '2026-12-07 16:24:17.077287+00', '2026-12-07 16:24:17.077287+00', '2026-12-07 16:24:17.08+00', NULL, NULL, NULL, NULL, NULL, NULL, NULL),
	(445643004798139, 972024867742770, 472045609247864, 'member', 'active', NULL, '2026-12-07 16:24:17.09288+00', NULL, false, true, NULL, NULL, '2026-12-07 16:24:17.09288+00', '2026-12-07 16:24:17.09288+00', NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL),
	(394582690198604, 504181135021108, 900194175677628, 'admin', 'active', NULL, '2026-12-07 16:24:17.099+00', NULL, false, true, NULL, NULL, '2026-12-07 16:24:17.09691+00', '2026-12-07 16:24:17.09691+00', '2026-12-07 16:24:17.099+00', NULL, NULL, NULL, NULL, NULL, NULL, NULL),
	(741505406477549, 972024867742770, 900194175677628, 'member', 'active', NULL, '2026-12-07 16:24:17.112254+00', NULL, false, true, NULL, NULL, '2026-12-07 16:24:17.112254+00', '2026-12-07 16:24:17.112254+00', NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL),
	(862395849348140, 815535209342132, 900194175677628, 'member', 'active', NULL, '2026-12-07 16:24:17.11498+00', NULL, false, true, NULL, NULL, '2026-12-07 16:24:17.11498+00', '2026-12-07 16:24:17.11498+00', NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL),
	(426517596447787, 815535209342132, 223244206818538, 'admin', 'active', NULL, '2026-12-07 16:24:17.123+00', NULL, false, true, NULL, NULL, '2026-12-07 16:24:17.119022+00', '2026-12-07 16:24:17.119022+00', '2026-12-07 16:24:17.123+00', NULL, NULL, NULL, NULL, NULL, NULL, NULL),
	(578210945295459, 253696987362463, 223244206818538, 'member', 'active', NULL, '2026-12-07 16:24:17.13643+00', NULL, false, true, NULL, NULL, '2026-12-07 16:24:17.13643+00', '2026-12-07 16:24:17.13643+00', NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL),
	(216311833310450, 972024867742770, 163311912076323, 'admin', 'active', NULL, '2026-12-07 16:24:17.144+00', NULL, false, true, NULL, NULL, '2026-12-07 16:24:17.140317+00', '2026-12-07 16:24:17.140317+00', '2026-12-07 16:24:17.144+00', NULL, NULL, NULL, NULL, NULL, NULL, NULL),
	(631409998652507, 699666696811555, 163311912076323, 'member', 'active', NULL, '2026-12-07 16:24:17.153337+00', NULL, false, true, NULL, NULL, '2026-12-07 16:24:17.153337+00', '2026-12-07 16:24:17.153337+00', NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL),
	(342536544560311, 972024867742770, 142125450200167, 'admin', 'active', NULL, '2026-12-07 16:24:20.314+00', NULL, false, true, NULL, NULL, '2026-12-07 16:24:20.303761+00', '2026-12-07 16:24:20.303761+00', '2026-12-07 16:24:20.314+00', NULL, NULL, NULL, NULL, NULL, NULL, NULL),
	(379208905266309, 972024867742770, 137785707447300, 'admin', 'active', NULL, '2026-12-07 16:24:20.352+00', NULL, false, true, NULL, NULL, '2026-12-07 16:24:20.346152+00', '2026-12-07 16:24:20.346152+00', '2026-12-07 16:24:20.352+00', NULL, NULL, NULL, NULL, NULL, NULL, NULL),
	(644353334584451, 604834873181411, 987739227923484, 'admin', 'active', NULL, '2026-12-07 16:24:20.43+00', NULL, false, true, NULL, NULL, '2026-12-07 16:24:20.426425+00', '2026-12-07 16:24:20.426425+00', '2026-12-07 16:24:20.43+00', NULL, NULL, NULL, NULL, NULL, NULL, NULL),
	(620098350830650, 523725720589414, 586247096632357, 'member', 'active', NULL, '2026-12-07 16:24:20.465457+00', NULL, false, true, NULL, NULL, '2026-12-07 16:24:20.465457+00', '2026-12-07 16:24:20.465457+00', NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL),
	(248757498672351, 501980417234007, 586247096632357, 'member', 'active', NULL, '2026-12-07 16:24:20.469643+00', NULL, false, true, NULL, NULL, '2026-12-07 16:24:20.469643+00', '2026-12-07 16:24:20.469643+00', NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL),
	(629453222917367, 536475674240073, 586247096632357, 'member', 'active', NULL, '2026-12-07 16:24:20.472106+00', NULL, false, true, NULL, NULL, '2026-12-07 16:24:20.472106+00', '2026-12-07 16:24:20.472106+00', NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL),
	(749894588777722, 263373140309187, 586247096632357, 'member', 'active', NULL, '2026-12-07 16:24:20.474863+00', NULL, false, true, NULL, NULL, '2026-12-07 16:24:20.474863+00', '2026-12-07 16:24:20.474863+00', NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL),
	(616359449502805, 110750750884994, 586247096632357, 'member', 'active', NULL, '2026-12-07 16:24:20.477347+00', NULL, false, true, NULL, NULL, '2026-12-07 16:24:20.477347+00', '2026-12-07 16:24:20.477347+00', NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL),
	(134559940314207, 765794065781919, 586247096632357, 'member', 'active', NULL, '2026-12-07 16:24:20.480185+00', NULL, false, true, NULL, NULL, '2026-12-07 16:24:20.480185+00', '2026-12-07 16:24:20.480185+00', NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL),
	(182154527945746, 523725720589414, 900194175677628, 'member', 'active', NULL, '2026-12-07 16:24:20.492557+00', NULL, false, true, NULL, NULL, '2026-12-07 16:24:20.492557+00', '2026-12-07 16:24:20.492557+00', NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL),
	(135685356811502, 501980417234007, 900194175677628, 'member', 'active', NULL, '2026-12-07 16:24:20.495077+00', NULL, false, true, NULL, NULL, '2026-12-07 16:24:20.495077+00', '2026-12-07 16:24:20.495077+00', NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL),
	(362803868505229, 536475674240073, 900194175677628, 'member', 'active', NULL, '2026-12-07 16:24:20.497503+00', NULL, false, true, NULL, NULL, '2026-12-07 16:24:20.497503+00', '2026-12-07 16:24:20.497503+00', NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL),
	(413913199191209, 604834873181411, 142125450200167, 'member', 'active', NULL, '2026-12-07 16:24:20.512496+00', NULL, false, true, NULL, NULL, '2026-12-07 16:24:20.512496+00', '2026-12-07 16:24:20.512496+00', NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL),
	(230025632433344, 699666696811555, 137785707447300, 'member', 'active', NULL, '2026-12-07 16:24:20.515252+00', NULL, false, true, NULL, NULL, '2026-12-07 16:24:20.515252+00', '2026-12-07 16:24:20.515252+00', NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL),
	(374861828658245, 420507805709553, 586247096632357, 'moderator', 'active', NULL, '2026-12-07 16:24:20.444095+00', NULL, false, true, NULL, NULL, '2026-12-07 16:24:20.444095+00', '2026-12-07 16:24:20.526+00', NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL),
	(316923353724087, 590508673303711, 586247096632357, 'member', 'banned', NULL, '2026-12-07 16:24:20.458338+00', NULL, false, true, NULL, 'Gentagne reklamer', '2026-12-07 16:24:20.458338+00', '2026-12-07 16:24:20.563+00', NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL),
	(934923623195690, 126825772090483, 586247096632357, 'member', 'expelled', NULL, NULL, NULL, false, true, NULL, 'Kom aldrig til møderne', '2026-12-07 16:24:20.46179+00', '2026-12-07 16:24:20.575+00', NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL),
	(895657878311992, 586989810046142, 586247096632357, 'member', 'invited', NULL, NULL, NULL, false, true, NULL, NULL, '2026-12-07 16:24:20.583749+00', '2026-12-07 16:24:20.583749+00', NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL),
	(675224462255274, 420507805709553, 900194175677628, 'moderator', 'active', NULL, '2026-12-07 16:24:20.48269+00', NULL, false, true, NULL, NULL, '2026-12-07 16:24:20.48269+00', '2026-12-07 16:24:20.673+00', NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL),
	(507570673202178, 590508673303711, 900194175677628, 'member', 'banned', NULL, '2026-12-07 16:24:20.487573+00', NULL, false, true, NULL, 'Gentagne reklamer', '2026-12-07 16:24:20.487573+00', '2026-12-07 16:24:20.691+00', NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL),
	(906107559138450, 126825772090483, 900194175677628, 'member', 'expelled', NULL, NULL, NULL, false, true, NULL, 'Kom aldrig til møderne', '2026-12-07 16:24:20.490282+00', '2026-12-07 16:24:20.699+00', NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL),
	(871611870188742, 586989810046142, 900194175677628, 'member', 'invited', NULL, NULL, NULL, false, true, NULL, NULL, '2026-12-07 16:24:20.70625+00', '2026-12-07 16:24:20.70625+00', NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL),
	(558492145640606, 420507805709553, 472045609247864, 'moderator', 'active', NULL, '2026-12-07 16:24:20.501034+00', NULL, false, true, NULL, NULL, '2026-12-07 16:24:20.501034+00', '2026-12-07 16:24:20.726+00', NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL),
	(818803063690278, 590508673303711, 472045609247864, 'member', 'banned', NULL, '2026-12-07 16:24:20.506803+00', NULL, false, true, NULL, 'Gentagne reklamer', '2026-12-07 16:24:20.506803+00', '2026-12-07 16:24:20.743+00', NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL),
	(253808709952681, 126825772090483, 472045609247864, 'member', 'expelled', NULL, NULL, NULL, false, true, NULL, 'Kom aldrig til møderne', '2026-12-07 16:24:20.509598+00', '2026-12-07 16:24:20.751+00', NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL),
	(146583770096802, 586989810046142, 472045609247864, 'member', 'invited', NULL, NULL, NULL, false, true, NULL, NULL, '2026-12-07 16:24:20.75681+00', '2026-12-07 16:24:20.75681+00', NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL),
	(272842128680188, 822316599399507, 900194175677628, 'member', 'pending', NULL, NULL, NULL, false, true, NULL, NULL, '2026-12-07 16:24:20.829412+00', '2026-12-07 16:24:20.829412+00', NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL),
	(367540105135236, 822316599399507, 472045609247864, 'member', 'pending', NULL, NULL, NULL, false, true, NULL, NULL, '2026-12-07 16:24:20.839118+00', '2026-12-07 16:24:20.839118+00', NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL),
	(377910737953815, 176515626120439, 586247096632357, 'admin', 'active', NULL, '2026-12-07 16:24:20.451677+00', NULL, false, true, NULL, NULL, '2026-12-07 16:24:20.451677+00', '2026-12-07 16:24:20.848+00', NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL),
	(162901375431824, 375119256474759, 586247096632357, 'member', 'active', NULL, '2026-12-07 16:24:20.455088+00', NULL, false, true, NULL, NULL, '2026-12-07 16:24:20.455088+00', '2026-12-07 16:24:20.542+00', NULL, NULL, NULL, '2099-01-01 00:00:00+00', 'Tonen i kommentarerne', NULL, NULL, NULL),
	(433944906814572, 375119256474759, 900194175677628, 'member', 'active', NULL, '2026-12-07 16:24:20.485107+00', NULL, false, true, NULL, NULL, '2026-12-07 16:24:20.485107+00', '2026-12-07 16:24:20.682+00', NULL, NULL, NULL, '2099-01-01 00:00:00+00', 'Tonen i kommentarerne', NULL, NULL, NULL),
	(874765731513401, 375119256474759, 472045609247864, 'member', 'active', NULL, '2026-12-07 16:24:20.503955+00', NULL, false, true, NULL, NULL, '2026-12-07 16:24:20.503955+00', '2026-12-07 16:24:20.734+00', NULL, NULL, NULL, '2099-01-01 00:00:00+00', 'Tonen i kommentarerne', NULL, NULL, NULL);


--
-- Data for Name: message_attachments; Type: TABLE DATA; Schema: public; Owner: -
--



--
-- Data for Name: message_reactions; Type: TABLE DATA; Schema: public; Owner: -
--



--
-- Data for Name: messenger_import_authors; Type: TABLE DATA; Schema: public; Owner: -
--



--
-- Data for Name: messenger_import_items; Type: TABLE DATA; Schema: public; Owner: -
--



--
-- Data for Name: messenger_import_media; Type: TABLE DATA; Schema: public; Owner: -
--



--
-- Data for Name: moderation_flags; Type: TABLE DATA; Schema: public; Owner: -
--



--
-- Data for Name: moderation_words; Type: TABLE DATA; Schema: public; Owner: -
--



--
-- Data for Name: news_items; Type: TABLE DATA; Schema: public; Owner: -
--



--
-- Data for Name: news_prefs; Type: TABLE DATA; Schema: public; Owner: -
--



--
-- Data for Name: notification_email_batches; Type: TABLE DATA; Schema: public; Owner: -
--



--
-- Data for Name: notification_preferences; Type: TABLE DATA; Schema: public; Owner: -
--



--
-- Data for Name: notifications; Type: TABLE DATA; Schema: public; Owner: -
--

INSERT INTO public.notifications (id, user_id, notification_type, read, actor_id, group_id, root_post_id, post_id, data, created_at, in_bell, push_held_at, pushed_at) VALUES
	(620569394746462, 253696987362463, 1011, false, 972024867742770, 192228932138207, NULL, NULL, '{"group": "Løbeklubben Valby", "event_id": 375738314064962, "event_title": "Fælles løbetur rundt om Damhussøen", "display_name": "Mette Jensen"}', '2026-12-07 16:24:18.095+00', true, NULL, NULL),
	(576542998553744, 253696987362463, 1011, false, 815535209342132, 192228932138207, NULL, NULL, '{"group": "Løbeklubben Valby", "event_id": 375738314064962, "event_title": "Fælles løbetur rundt om Damhussøen", "display_name": "Søren Madsen"}', '2026-12-07 16:24:18.166+00', true, NULL, NULL),
	(870080918123769, 604834873181411, 1011, false, 972024867742770, 415331869799554, NULL, NULL, '{"group": "Strikkecafé i Aarhus", "event_id": 563481085654112, "event_title": "Strik og kaffe", "display_name": "Mette Jensen"}', '2026-12-07 16:24:18.248+00', true, NULL, NULL),
	(136723475465420, 604834873181411, 1011, false, 504181135021108, 415331869799554, NULL, NULL, '{"group": "Strikkecafé i Aarhus", "event_id": 563481085654112, "event_title": "Strik og kaffe", "display_name": "Karin Holm"}', '2026-12-07 16:24:18.278+00', true, NULL, NULL),
	(333658054845535, 972024867742770, 1016, false, 699666696811555, NULL, NULL, NULL, '{"gated": true, "excerpt": "", "is_group": false, "message_id": 184997585829600, "display_name": "Jens Nielsen", "conversation_id": 733156448707822, "participant_count": 2}', '2026-12-07 16:24:18.302+00', true, NULL, NULL),
	(960944646083692, 699666696811555, 1016, false, 972024867742770, NULL, NULL, NULL, '{"gated": false, "excerpt": "dm1.Hrxd4qjL5c9GPI7ZE9EuMii0etM9Zf8GPWnNwa6vQatjKPbE0FgkkjfiWBwkJ01Jw5hXAKwmy6N_s9NRTYMGsbuU9EJ9HqT42EXNimxTo01m", "is_group": false, "message_id": 184997585833701, "display_name": "Mette Jensen", "conversation_id": 733156448707822, "participant_count": 2}', '2026-12-07 16:24:18.342+00', true, NULL, NULL),
	(601755589739720, 972024867742770, 1016, false, 699666696811555, NULL, NULL, NULL, '{"gated": false, "excerpt": "dm1.W0yW4hUmJkRL3HnPDZdP836joVgTkMiX2Ya-FLq4Qk2IFC_mMrehdSOltIg-oU4hkFCFzC4iWCvmMggf7LkztRGrCKIxFg", "is_group": false, "message_id": 184997585836102, "display_name": "Jens Nielsen", "conversation_id": 733156448707822, "participant_count": 2}', '2026-12-07 16:24:18.365+00', true, NULL, NULL),
	(615366094881957, 972024867742770, 1016, false, 504181135021108, NULL, NULL, NULL, '{"gated": true, "excerpt": "", "is_group": true, "message_id": 184997585838803, "display_name": "Karin Holm", "conversation_id": 870885599147249, "participant_count": 3}', '2026-12-07 16:24:18.391+00', true, NULL, NULL),
	(347991727260912, 815535209342132, 1016, false, 504181135021108, NULL, NULL, NULL, '{"gated": true, "excerpt": "", "is_group": true, "message_id": 184997585838803, "display_name": "Karin Holm", "conversation_id": 870885599147249, "participant_count": 3}', '2026-12-07 16:24:18.391+00', true, NULL, NULL),
	(457315800233014, 504181135021108, 1016, false, 815535209342132, NULL, NULL, NULL, '{"gated": false, "excerpt": "dm1.7vT_XqLmV05O8tT7IEmiFJlZ0vDfoVUWaKO1NYYSJlzy30O1cZaYsJWIEg", "is_group": true, "message_id": 184997585842904, "display_name": "Søren Madsen", "conversation_id": 870885599147249, "participant_count": 3}', '2026-12-07 16:24:18.433+00', true, NULL, NULL),
	(766705984849129, 972024867742770, 1016, false, 815535209342132, NULL, NULL, NULL, '{"gated": false, "excerpt": "dm1.bC7x6LbaQmuLFWaI3luTEUeCvVxkHpsdiEDbonqRJbNcIaXsqG-6yHw01Q", "is_group": true, "message_id": 184997585842904, "display_name": "Søren Madsen", "conversation_id": 870885599147249, "participant_count": 3}', '2026-12-07 16:24:18.433+00', true, NULL, NULL),
	(129547979945133, 972024867742770, 1001, false, 699666696811555, 586247096632357, 796757321286687, 796757321286687, '{"group": "Haveklubben Østerbro", "excerpt": "Hej alle sammen! Foråret er på vej, og bedene trænger til en kærlig hånd. Vi mødes ved redskabsskur…", "reaction": "👍", "topic_title": "Arbejdsdag i haven", "display_name": "Jens Nielsen"}', '2026-12-07 13:24:17.210045+00', true, NULL, NULL),
	(717070926693490, 972024867742770, 1001, false, 604834873181411, 586247096632357, 796757321286687, 796757321286687, '{"group": "Haveklubben Østerbro", "excerpt": "Hej alle sammen! Foråret er på vej, og bedene trænger til en kærlig hånd. Vi mødes ved redskabsskur…", "reaction": "👍", "topic_title": "Arbejdsdag i haven", "display_name": "Anne Larsen"}', '2026-12-07 13:24:17.210045+00', true, NULL, NULL),
	(980796103779348, 972024867742770, 1001, false, 253696987362463, 586247096632357, 796757321286687, 796757321286687, '{"group": "Haveklubben Østerbro", "excerpt": "Hej alle sammen! Foråret er på vej, og bedene trænger til en kærlig hånd. Vi mødes ved redskabsskur…", "reaction": "❤️", "topic_title": "Arbejdsdag i haven", "display_name": "Ole Pedersen"}', '2026-12-07 13:24:17.210045+00', true, NULL, NULL),
	(746477386400827, 972024867742770, 1001, false, 815535209342132, 586247096632357, 796757321286687, 796757321286687, '{"group": "Haveklubben Østerbro", "excerpt": "Hej alle sammen! Foråret er på vej, og bedene trænger til en kærlig hånd. Vi mødes ved redskabsskur…", "reaction": "🌱", "topic_title": "Arbejdsdag i haven", "display_name": "Søren Madsen"}', '2026-12-07 13:24:17.210045+00', true, NULL, NULL),
	(987378501039329, 972024867742770, 1005, false, 699666696811555, 586247096632357, 796757321286687, 269942884836523, '{"group": "Haveklubben Østerbro", "excerpt": "Jeg tager gerne æbletræerne. Har nogen en ordentlig grensaks?", "topic_title": "Arbejdsdag i haven", "display_name": "Jens Nielsen", "is_reply_to_comment": false}', '2026-12-07 13:54:17.387262+00', true, NULL, NULL),
	(898728782890050, 699666696811555, 1001, false, 972024867742770, 586247096632357, 796757321286687, 269942884836523, '{"group": "Haveklubben Østerbro", "excerpt": "Jeg tager gerne æbletræerne. Har nogen en ordentlig grensaks?", "reaction": "👍", "topic_title": "Arbejdsdag i haven", "display_name": "Mette Jensen"}', '2026-12-07 13:54:17.387262+00', true, NULL, NULL),
	(597122948965515, 699666696811555, 1005, false, 253696987362463, 586247096632357, 796757321286687, 477488824607873, '{"group": "Haveklubben Østerbro", "excerpt": "Jeg har en, du kan låne. Den ligger i skuret.", "topic_title": "Arbejdsdag i haven", "display_name": "Ole Pedersen", "is_reply_to_comment": true}', '2026-12-07 14:24:17.445267+00', true, NULL, NULL),
	(751836175475862, 972024867742770, 1005, false, 604834873181411, 586247096632357, 796757321286687, 801544402998330, '{"group": "Haveklubben Østerbro", "excerpt": "Jeg kan desværre kun om søndagen, men så kommer jeg med kage 🍰", "topic_title": "Arbejdsdag i haven", "display_name": "Anne Larsen", "is_reply_to_comment": false}', '2026-12-07 15:24:17.48275+00', true, NULL, NULL),
	(717670284805361, 253696987362463, 1001, false, 815535209342132, 192228932138207, 156449115132943, 156449115132943, '{"group": "Løbeklubben Valby", "excerpt": "Godt løbet i morges, alle sammen! 7 km i regnvejr — I er seje. 💪", "reaction": "👍", "display_name": "Søren Madsen"}', '2026-12-07 04:24:17.832104+00', true, NULL, NULL),
	(479046603682946, 586989810046142, 1020, false, 504181135021108, 472045609247864, NULL, NULL, '{"group": "Planlægning af sommerfesten", "group_id": 472045609247864, "display_name": "Karin Holm", "invite_token": "k1.AAAAAAAAAAPidJLa32IDACw0xNK_Qe_Bx"}', '2026-12-07 16:24:20.772+00', true, NULL, NULL),
	(981099565716574, 504181135021108, 1003, false, 822316599399507, 900194175677628, NULL, NULL, '{"group": "Digitale frivillige", "user_id": 822316599399507, "group_id": 900194175677628, "display_name": "Pernille Friis"}', '2026-12-07 16:24:20.834+00', true, NULL, NULL),
	(644629583398074, 504181135021108, 1003, false, 822316599399507, 472045609247864, NULL, NULL, '{"group": "Planlægning af sommerfesten", "user_id": 822316599399507, "group_id": 472045609247864, "display_name": "Pernille Friis"}', '2026-12-07 16:24:20.843+00', true, NULL, NULL),
	(594779078825086, 699666696811555, 1015, false, 604834873181411, 586247096632357, 796757321286687, 801544402998330, '{"group": "Haveklubben Østerbro", "excerpt": "Jeg kan desværre kun om søndagen, men så kommer jeg med kage 🍰", "topic_title": "Arbejdsdag i haven", "display_name": "Anne Larsen"}', '2026-12-07 15:24:17.48275+00', true, NULL, NULL),
	(864691901047924, 815535209342132, 1001, false, 972024867742770, 586247096632357, 598023849841673, 598023849841673, '{"group": "Haveklubben Østerbro", "excerpt": "Nogen der vil bytte squashplanter for tomatplanter? Jeg har sået alt for mange 😅", "reaction": "😂", "display_name": "Mette Jensen"}', '2026-12-06 20:24:17.5086+00', true, NULL, NULL),
	(505947333284957, 815535209342132, 1001, false, 604834873181411, 586247096632357, 598023849841673, 598023849841673, '{"group": "Haveklubben Østerbro", "excerpt": "Nogen der vil bytte squashplanter for tomatplanter? Jeg har sået alt for mange 😅", "reaction": "😂", "display_name": "Anne Larsen"}', '2026-12-06 20:24:17.5086+00', true, NULL, NULL),
	(535025371165894, 815535209342132, 1005, false, 972024867742770, 586247096632357, 598023849841673, 817820336018587, '{"group": "Haveklubben Østerbro", "excerpt": "Ja tak! Jeg har tre ekstra tomater af sorten Gardener''s Delight.", "display_name": "Mette Jensen", "is_reply_to_comment": false}', '2026-12-06 22:24:17.56986+00', true, NULL, NULL),
	(948223209989338, 972024867742770, 1004, false, 253696987362463, 586247096632357, 890331640390664, 890331640390664, '{"group": "Haveklubben Østerbro", "excerpt": "Vi gentager succesen fra sidste år med fællesspisning i haven. Alle tager en ret med, og vi sørger…", "topic_title": "Fællesspisningsarrangementet i juni", "display_name": "Ole Pedersen"}', '2026-12-04 18:24:17.599671+00', true, NULL, NULL),
	(457917912982570, 253696987362463, 1001, false, 972024867742770, 586247096632357, 890331640390664, 890331640390664, '{"group": "Haveklubben Østerbro", "excerpt": "Vi gentager succesen fra sidste år med fællesspisning i haven. Alle tager en ret med, og vi sørger…", "reaction": "🎉", "topic_title": "Fællesspisningsarrangementet i juni", "display_name": "Mette Jensen"}', '2026-12-04 18:24:17.599671+00', true, NULL, NULL),
	(161127532913757, 253696987362463, 1001, false, 699666696811555, 586247096632357, 890331640390664, 890331640390664, '{"group": "Haveklubben Østerbro", "excerpt": "Vi gentager succesen fra sidste år med fællesspisning i haven. Alle tager en ret med, og vi sørger…", "reaction": "🎉", "topic_title": "Fællesspisningsarrangementet i juni", "display_name": "Jens Nielsen"}', '2026-12-04 18:24:17.599671+00', true, NULL, NULL),
	(234123173246190, 253696987362463, 1001, false, 604834873181411, 586247096632357, 890331640390664, 890331640390664, '{"group": "Haveklubben Østerbro", "excerpt": "Vi gentager succesen fra sidste år med fællesspisning i haven. Alle tager en ret med, og vi sørger…", "reaction": "❤️", "topic_title": "Fællesspisningsarrangementet i juni", "display_name": "Anne Larsen"}', '2026-12-04 18:24:17.599671+00', true, NULL, NULL),
	(652273387353250, 972024867742770, 1005, false, 699666696811555, 163311912076323, 426478196868257, 830219497436226, '{"group": "Bestyrelsen", "excerpt": "Tak for referatet. Ingen rettelser herfra.", "topic_title": "Referat fra bestyrelsesmødet", "display_name": "Jens Nielsen", "is_reply_to_comment": false}', '2026-12-06 12:24:17.685244+00', true, NULL, NULL),
	(935811864659170, 604834873181411, 1001, false, 972024867742770, 415331869799554, 420193304831069, 420193304831069, '{"group": "Strikkecafé i Aarhus", "excerpt": "Se lige den hue, Karin strikkede færdig i går! Mønsteret hedder \"Bølgen\" og er gratis — jeg tager e…", "reaction": "😍", "display_name": "Mette Jensen"}', '2026-12-07 08:24:17.706427+00', true, NULL, NULL),
	(498615231198224, 604834873181411, 1001, false, 504181135021108, 415331869799554, 420193304831069, 420193304831069, '{"group": "Strikkecafé i Aarhus", "excerpt": "Se lige den hue, Karin strikkede færdig i går! Mønsteret hedder \"Bølgen\" og er gratis — jeg tager e…", "reaction": "❤️", "display_name": "Karin Holm"}', '2026-12-07 08:24:17.706427+00', true, NULL, NULL),
	(916297184166928, 604834873181411, 1005, false, 504181135021108, 415331869799554, 420193304831069, 645726470894770, '{"group": "Strikkecafé i Aarhus", "excerpt": "Tak! Den tog kun tre aftener 🧶", "display_name": "Karin Holm", "is_reply_to_comment": false}', '2026-12-07 09:24:17.752632+00', true, NULL, NULL),
	(939908371297480, 604834873181411, 1005, false, 972024867742770, 415331869799554, 420193304831069, 679137651172514, '{"group": "Strikkecafé i Aarhus", "excerpt": "Den er så fin. Jeg vil gerne have en kopi af mønsteret.", "display_name": "Mette Jensen", "is_reply_to_comment": false}', '2026-12-07 10:24:17.776557+00', true, NULL, NULL),
	(847611072140541, 504181135021108, 1015, false, 972024867742770, 415331869799554, 420193304831069, 679137651172514, '{"group": "Strikkecafé i Aarhus", "excerpt": "Den er så fin. Jeg vil gerne have en kopi af mønsteret.", "display_name": "Mette Jensen"}', '2026-12-07 10:24:17.776557+00', true, NULL, NULL),
	(764636743406755, 972024867742770, 1005, false, 604834873181411, 415331869799554, 777321523459297, 402594665686242, '{"group": "Strikkecafé i Aarhus", "excerpt": "Det viser jeg dig gerne på tirsdag. Tricket er at tage maskerne et halvt led inde.", "display_name": "Anne Larsen", "is_reply_to_comment": false}', '2026-12-05 16:24:17.816404+00', true, NULL, NULL),
	(305051466671314, 253696987362463, 1001, false, 972024867742770, 192228932138207, 156449115132943, 156449115132943, '{"group": "Løbeklubben Valby", "excerpt": "Godt løbet i morges, alle sammen! 7 km i regnvejr — I er seje. 💪", "reaction": "💪", "display_name": "Mette Jensen"}', '2026-12-07 04:24:17.832104+00', true, NULL, NULL),
	(217023289066697, 253696987362463, 1001, false, 699666696811555, 192228932138207, 156449115132943, 156449115132943, '{"group": "Løbeklubben Valby", "excerpt": "Godt løbet i morges, alle sammen! 7 km i regnvejr — I er seje. 💪", "reaction": "💪", "display_name": "Jens Nielsen"}', '2026-12-07 04:24:17.832104+00', true, NULL, NULL),
	(633338667041859, 253696987362463, 1005, false, 699666696811555, 192228932138207, 156449115132943, 351627928048832, '{"group": "Løbeklubben Valby", "excerpt": "Mine sko er stadig ikke tørre 😄", "display_name": "Jens Nielsen", "is_reply_to_comment": false}', '2026-12-07 05:24:17.884618+00', true, NULL, NULL),
	(143473083180067, 504181135021108, 1005, false, 972024867742770, 472045609247864, 155264517321895, 142503791477855, '{"group": "Planlægning af sommerfesten", "excerpt": "Jeg tager pynten og laver en playliste.", "topic_title": "Hvem tager sig af hvad?", "display_name": "Mette Jensen", "is_reply_to_comment": false}', '2026-12-06 01:24:17.921855+00', true, NULL, NULL),
	(562441596716033, 504181135021108, 1001, false, 815535209342132, 900194175677628, 375111323407613, 375111323407613, '{"group": "Digitale frivillige", "excerpt": "Husk: når et medlem ringer og ikke kan logge ind, så spørg først, om de har opdateret appen. Det lø…", "reaction": "👍", "display_name": "Søren Madsen"}', '2026-12-06 14:24:17.940876+00', true, NULL, NULL),
	(465219925005503, 504181135021108, 1001, false, 972024867742770, 900194175677628, 375111323407613, 375111323407613, '{"group": "Digitale frivillige", "excerpt": "Husk: når et medlem ringer og ikke kan logge ind, så spørg først, om de har opdateret appen. Det lø…", "reaction": "👍", "display_name": "Mette Jensen"}', '2026-12-06 14:24:17.940876+00', true, NULL, NULL),
	(998509854639194, 815535209342132, 1001, false, 253696987362463, 223244206818538, 516738446071002, 516738446071002, '{"group": "Fuglekiggere på Amager", "excerpt": "Vi så både rørhøg og skeheje på søndagens tur. Næste tur bliver i maj — følg med her.", "reaction": "🐦", "topic_title": "Tur til Kalvebod Fælled", "display_name": "Ole Pedersen"}', '2026-12-03 22:24:17.978015+00', true, NULL, NULL),
	(313621224273148, 586989810046142, 1020, false, 972024867742770, 586247096632357, NULL, NULL, '{"group": "Haveklubben Østerbro", "group_id": 586247096632357, "display_name": "Mette Jensen", "invite_token": "k1.AAAAAAAAAAEtALmjsAZtwSwxdo-60tFMx"}', '2026-12-07 16:24:20.602+00', true, NULL, NULL),
	(396607203493005, 586989810046142, 1020, false, 504181135021108, 900194175677628, NULL, NULL, '{"group": "Digitale frivillige", "group_id": 900194175677628, "display_name": "Karin Holm", "invite_token": "k1.AAAAAAAAAAKAFYIO8GQxbTOP3eem2q1qx"}', '2026-12-07 16:24:20.721+00', true, NULL, NULL),
	(799357683590188, 699666696811555, 1004, false, 972024867742770, 163311912076323, 954130797220980, 954130797220980, '{"excerpt": "Kære alle. Generalforsamlingen holdes i fælleshuset. Dagsordenen følger, og @[699666696811555] tage…", "topic_title": "Generalforsamling i april", "display_name": "Mette Jensen"}', '2026-12-07 16:24:21.004+00', true, NULL, NULL),
	(688259012850735, 375119256474759, 1025, false, NULL, 586247096632357, NULL, NULL, '{"group": "Haveklubben Østerbro", "until": "2099-01-01T00:00:00.000Z", "reason": "Tonen i kommentarerne", "group_id": 586247096632357}', '2026-12-07 16:24:20.547+00', true, NULL, NULL),
	(749457804883036, 375119256474759, 1025, false, NULL, 900194175677628, NULL, NULL, '{"group": "Digitale frivillige", "until": "2099-01-01T00:00:00.000Z", "reason": "Tonen i kommentarerne", "group_id": 900194175677628}', '2026-12-07 16:24:20.685+00', true, NULL, NULL),
	(375228019377343, 375119256474759, 1025, false, NULL, 472045609247864, NULL, NULL, '{"group": "Planlægning af sommerfesten", "until": "2099-01-01T00:00:00.000Z", "reason": "Tonen i kommentarerne", "group_id": 472045609247864}', '2026-12-07 16:24:20.737+00', true, NULL, NULL);


--
-- Data for Name: oidc_payloads; Type: TABLE DATA; Schema: public; Owner: -
--



--
-- Data for Name: pending_notification_emails; Type: TABLE DATA; Schema: public; Owner: -
--

INSERT INTO public.pending_notification_emails (id, user_id, notification_id, created_at) VALUES
	(1, 972024867742770, 333658054845535, '2026-12-07 16:24:18.283148+00'),
	(2, 699666696811555, 960944646083692, '2026-12-07 16:24:18.330628+00'),
	(3, 972024867742770, 601755589739720, '2026-12-07 16:24:18.354443+00'),
	(4, 972024867742770, 615366094881957, '2026-12-07 16:24:18.375669+00'),
	(5, 815535209342132, 347991727260912, '2026-12-07 16:24:18.375669+00'),
	(6, 504181135021108, 457315800233014, '2026-12-07 16:24:18.424692+00'),
	(7, 972024867742770, 766705984849129, '2026-12-07 16:24:18.424692+00');


--
-- Data for Name: personal_invite_links; Type: TABLE DATA; Schema: public; Owner: -
--



--
-- Data for Name: polls; Type: TABLE DATA; Schema: public; Owner: -
--

INSERT INTO public.polls (id, post_id, name, type, status, results, voters_visible, chart_type, min, max, close_at, created_at, updated_at) VALUES
	(210556440077539, 796757321286687, 'Hvilken dag passer dig?', 'regular', 'open', 'always', false, 'bar', NULL, NULL, NULL, '2026-12-07 16:24:17.172578+00', '2026-12-07 16:24:17.160762+00');


--
-- Data for Name: poll_options; Type: TABLE DATA; Schema: public; Owner: -
--

INSERT INTO public.poll_options (id, poll_id, digest, html, "position", created_at) VALUES
	(1, 210556440077539, '4c8ae05c5efabe4264f54a4087475bfb50be4dc9', 'Lørdag d. 12.', 0, '2026-12-07 16:24:17.160762+00'),
	(2, 210556440077539, '5b77af0ca7b4794564348aec51ddd53df6987e6d', 'Søndag d. 13.', 1, '2026-12-07 16:24:17.160762+00'),
	(3, 210556440077539, 'aba77cedf6acd33002980e333c5ee590da517fca', 'Lørdag d. 19.', 2, '2026-12-07 16:24:17.160762+00');


--
-- Data for Name: poll_votes; Type: TABLE DATA; Schema: public; Owner: -
--



--
-- Data for Name: post_attachments; Type: TABLE DATA; Schema: public; Owner: -
--



--
-- Data for Name: post_mentions; Type: TABLE DATA; Schema: public; Owner: -
--

INSERT INTO public.post_mentions (post_id, user_id, created_at) VALUES
	(890331640390664, 972024867742770, '2026-12-07 16:24:17.575424+00'),
	(152103472575721, 699666696811555, '2026-12-07 16:24:20.995731+00'),
	(954130797220980, 699666696811555, '2026-12-07 16:24:20.995731+00'),
	(971596201587884, 699666696811555, '2026-12-07 16:24:20.995731+00');


--
-- Data for Name: post_mutes; Type: TABLE DATA; Schema: public; Owner: -
--



--
-- Data for Name: post_reads; Type: TABLE DATA; Schema: public; Owner: -
--

INSERT INTO public.post_reads (id, user_id, post_id, last_seen_at, created_at, updated_at) VALUES
	(1, 699666696811555, 796757321286687, '2026-12-07 16:24:17.349+00', '2026-12-07 16:24:17.349044+00', '2026-12-07 16:24:17.349044+00'),
	(2, 253696987362463, 796757321286687, '2026-12-07 16:24:17.407+00', '2026-12-07 16:24:17.407938+00', '2026-12-07 16:24:17.407938+00'),
	(3, 604834873181411, 796757321286687, '2026-12-07 16:24:17.448+00', '2026-12-07 16:24:17.448069+00', '2026-12-07 16:24:17.448069+00'),
	(4, 972024867742770, 598023849841673, '2026-12-07 16:24:17.54+00', '2026-12-07 16:24:17.540683+00', '2026-12-07 16:24:17.540683+00'),
	(5, 699666696811555, 426478196868257, '2026-12-07 16:24:17.659+00', '2026-12-07 16:24:17.659582+00', '2026-12-07 16:24:17.659582+00'),
	(6, 504181135021108, 420193304831069, '2026-12-07 16:24:17.73+00', '2026-12-07 16:24:17.730585+00', '2026-12-07 16:24:17.730585+00'),
	(7, 972024867742770, 420193304831069, '2026-12-07 16:24:17.755+00', '2026-12-07 16:24:17.755221+00', '2026-12-07 16:24:17.755221+00'),
	(8, 604834873181411, 777321523459297, '2026-12-07 16:24:17.8+00', '2026-12-07 16:24:17.800927+00', '2026-12-07 16:24:17.800927+00'),
	(9, 699666696811555, 156449115132943, '2026-12-07 16:24:17.868+00', '2026-12-07 16:24:17.868299+00', '2026-12-07 16:24:17.868299+00'),
	(10, 972024867742770, 155264517321895, '2026-12-07 16:24:17.902+00', '2026-12-07 16:24:17.902622+00', '2026-12-07 16:24:17.902622+00');


--
-- Data for Name: processed_events; Type: TABLE DATA; Schema: public; Owner: -
--



--
-- Data for Name: push_subscriptions; Type: TABLE DATA; Schema: public; Owner: -
--



--
-- Data for Name: reactions; Type: TABLE DATA; Schema: public; Owner: -
--

INSERT INTO public.reactions (id, post_id, user_id, emoji, custom_emoji_url, created_at) VALUES
	(1, 796757321286687, 699666696811555, '👍', NULL, '2026-12-07 16:24:17.215136+00'),
	(2, 796757321286687, 604834873181411, '👍', NULL, '2026-12-07 16:24:17.258529+00'),
	(3, 796757321286687, 253696987362463, '❤️', NULL, '2026-12-07 16:24:17.293927+00'),
	(4, 796757321286687, 815535209342132, '🌱', NULL, '2026-12-07 16:24:17.330187+00'),
	(5, 269942884836523, 972024867742770, '👍', NULL, '2026-12-07 16:24:17.389734+00'),
	(6, 598023849841673, 972024867742770, '😂', NULL, '2026-12-07 16:24:17.511216+00'),
	(7, 598023849841673, 604834873181411, '😂', NULL, '2026-12-07 16:24:17.529233+00'),
	(8, 890331640390664, 972024867742770, '🎉', NULL, '2026-12-07 16:24:17.602192+00'),
	(9, 890331640390664, 699666696811555, '🎉', NULL, '2026-12-07 16:24:17.614727+00'),
	(10, 890331640390664, 604834873181411, '❤️', NULL, '2026-12-07 16:24:17.62806+00'),
	(11, 420193304831069, 972024867742770, '😍', NULL, '2026-12-07 16:24:17.708785+00'),
	(12, 420193304831069, 504181135021108, '❤️', NULL, '2026-12-07 16:24:17.719567+00'),
	(13, 156449115132943, 972024867742770, '💪', NULL, '2026-12-07 16:24:17.834345+00'),
	(14, 156449115132943, 699666696811555, '💪', NULL, '2026-12-07 16:24:17.845773+00'),
	(15, 156449115132943, 815535209342132, '👍', NULL, '2026-12-07 16:24:17.857021+00'),
	(16, 375111323407613, 815535209342132, '👍', NULL, '2026-12-07 16:24:17.943343+00'),
	(17, 375111323407613, 972024867742770, '👍', NULL, '2026-12-07 16:24:17.954328+00'),
	(18, 516738446071002, 253696987362463, '🐦', NULL, '2026-12-07 16:24:17.980173+00');


--
-- Data for Name: sessions; Type: TABLE DATA; Schema: public; Owner: -
--

INSERT INTO public.sessions (id, user_id, token_hash, user_agent, ip_address, last_seen_at, expires_at, revoked_at, created_at) VALUES
	(494330654299261, 972024867742770, 'k1.da13fadf867c7acb1c915ee48072adc3b249969d04910b49e3ea1862e66f51b1', 'replay / mette', NULL, NULL, '2099-01-01 00:00:00+00', NULL, '2026-12-07 16:24:21.254135+00'),
	(882007515419700, 253696987362463, 'k1.5ad33097601aae8b8dd6cd58558fc2fa77c50e1275411ad191dfdbb2f896b7e5', 'replay / ole', NULL, NULL, '2099-01-01 00:00:00+00', NULL, '2026-12-07 16:24:21.254135+00'),
	(672960045057133, 604834873181411, 'k1.1c6bd2b41fd88fba5785bc57a376c6b871ee6c9c825dfe6fcfd3202360ae074d', 'replay / anne', NULL, NULL, '2099-01-01 00:00:00+00', NULL, '2026-12-07 16:24:21.254135+00'),
	(106898937640120, 504181135021108, 'k1.a8829e68c75674d5a8d738f0ac388c7de396dc81c8234639e35d7c6009a7ebf9', 'replay / karin', NULL, NULL, '2099-01-01 00:00:00+00', NULL, '2026-12-07 16:24:21.254135+00'),
	(646038330356852, 699666696811555, 'k1.481e333e5288eb0415a4fa0e1af8a6940aa0cfa4c20884f524e5665e707bad73', 'replay / jens-revoked', NULL, NULL, '2099-01-01 00:00:00+00', '2026-12-01 00:00:00+00', '2026-12-07 16:24:21.254135+00'),
	(189786018452621, 815535209342132, 'k1.4548da22b5191b2524bfc9472f611a8f4a3810154062d4741d4efc03d1c51bf8', 'replay / soeren-expired', NULL, NULL, '2026-12-01 00:00:00+00', NULL, '2026-12-07 16:24:21.254135+00'),
	(372959229731980, 822316599399507, 'k1.b9691ec0668882df52257b89169fc4a58b82dd3063265e6a79ee7f0629abb39c', 'replay / pernille', NULL, NULL, '2099-01-01 00:00:00+00', NULL, '2026-12-07 16:24:21.254135+00'),
	(216956350555155, 586989810046142, 'k1.9225bb6589553487b07d75251a6b02744f1cc4481ded18ba4f986d9f5cf15a77', 'replay / ida', NULL, NULL, '2099-01-01 00:00:00+00', NULL, '2026-12-07 16:24:21.254135+00'),
	(509307060188376, 590508673303711, 'k1.2447d40898cbcc1e79e4e293bfb5fb4e5503bc6eb8d9fa0a07906aa47a986e6e', 'replay / bent', NULL, NULL, '2099-01-01 00:00:00+00', NULL, '2026-12-07 16:24:21.254135+00'),
	(696562563548192, 126825772090483, 'k1.69df1acdcb43f06166f71a38d0832ecb43b7a0a2262788bf5f39776524200eff', 'replay / erik', NULL, NULL, '2099-01-01 00:00:00+00', NULL, '2026-12-07 16:24:21.254135+00'),
	(788596226782301, 375119256474759, 'k1.c7a2a6afb8781d93450a29f325c2a951bffc628c4edb0d3f0b158a2034db611d', 'replay / susanne', NULL, NULL, '2099-01-01 00:00:00+00', NULL, '2026-12-07 16:24:21.254135+00'),
	(100240470873250, 420507805709553, 'k1.373f304b300d1a30abe7b72b10dd592a77edd371b0dcc70144475b6354a42404', 'replay / mads', NULL, NULL, '2099-01-01 00:00:00+00', NULL, '2026-12-07 16:24:21.254135+00'),
	(701482458125521, 176515626120439, 'k1.2d2d60e353c2b2f41dabc967b79d9bd3005625fe18bcab3eff0510390da76f40', 'replay / asta', NULL, NULL, '2099-01-01 00:00:00+00', NULL, '2026-12-07 16:24:21.254135+00'),
	(498698295346331, 523725720589414, 'k1.ce87fa2d5554b0a8282393d775ce6a15f3d35ccb896b69bbac8b0cde87f3d9d0', 'replay / kasper', NULL, NULL, '2099-01-01 00:00:00+00', NULL, '2026-12-07 16:24:21.254135+00'),
	(802520568558759, 501980417234007, 'k1.e5c1766d7a33753b694c1de81ce70c310e08265d1c182adb5a2a2a7ec4982417', 'replay / dorte', NULL, NULL, '2099-01-01 00:00:00+00', NULL, '2026-12-07 16:24:21.254135+00'),
	(861632960365687, 536475674240073, 'k1.9e26a9b859422d10db8f4d68b1d315306885d01010c74cb89d7c28dc672c543a', 'replay / ulla', NULL, NULL, '2099-01-01 00:00:00+00', NULL, '2026-12-07 16:24:21.254135+00'),
	(694667877512411, 263373140309187, 'k1.9275e91074a949a94321d31c4459886f436c982dc86648f7c18f1dc75f8c88a6', 'replay / emma', NULL, NULL, '2099-01-01 00:00:00+00', NULL, '2026-12-07 16:24:21.254135+00'),
	(279174194492662, 110750750884994, 'k1.54250b7b25571f46d3b01e90c73684d857c74516dc77dd6c60c4d1fcefe19e42', 'replay / nuka', NULL, NULL, '2099-01-01 00:00:00+00', NULL, '2026-12-07 16:24:21.254135+00'),
	(280772781327387, 456634374169695, 'k1.d0ab2244b2529016834ca2affd176a882d5546aa7a53cb1a546d1b504ab41289', 'replay / stig', NULL, NULL, '2099-01-01 00:00:00+00', NULL, '2026-12-07 16:24:21.254135+00'),
	(235587397706845, 765794065781919, 'k1.5d778c7e423d3ef3a065fca33c5ab1373a9063146f3dee1db3b55cdc156f7c1b', 'replay / gorm', NULL, NULL, '2099-01-01 00:00:00+00', NULL, '2026-12-07 16:24:21.254135+00');


--
-- Data for Name: signup_requests; Type: TABLE DATA; Schema: public; Owner: -
--



--
-- Data for Name: theta_verifications; Type: TABLE DATA; Schema: public; Owner: -
--



--
-- Data for Name: user_emoji_frequencies; Type: TABLE DATA; Schema: public; Owner: -
--

INSERT INTO public.user_emoji_frequencies (id, user_id, emoji, custom_emoji_url, count, last_used_at) VALUES
	(1, 699666696811555, '👍', NULL, 1, '2026-12-07 16:24:17.235+00'),
	(2, 604834873181411, '👍', NULL, 1, '2026-12-07 16:24:17.276+00'),
	(3, 253696987362463, '❤️', NULL, 1, '2026-12-07 16:24:17.312+00'),
	(4, 815535209342132, '🌱', NULL, 1, '2026-12-07 16:24:17.338+00'),
	(6, 972024867742770, '😂', NULL, 1, '2026-12-07 16:24:17.521+00'),
	(7, 604834873181411, '😂', NULL, 1, '2026-12-07 16:24:17.533+00'),
	(8, 972024867742770, '🎉', NULL, 1, '2026-12-07 16:24:17.606+00'),
	(9, 699666696811555, '🎉', NULL, 1, '2026-12-07 16:24:17.62+00'),
	(10, 604834873181411, '❤️', NULL, 1, '2026-12-07 16:24:17.631+00'),
	(11, 972024867742770, '😍', NULL, 1, '2026-12-07 16:24:17.712+00'),
	(12, 504181135021108, '❤️', NULL, 1, '2026-12-07 16:24:17.723+00'),
	(13, 972024867742770, '💪', NULL, 1, '2026-12-07 16:24:17.838+00'),
	(14, 699666696811555, '💪', NULL, 1, '2026-12-07 16:24:17.849+00'),
	(15, 815535209342132, '👍', NULL, 2, '2026-12-07 16:24:17.943343+00'),
	(5, 972024867742770, '👍', NULL, 2, '2026-12-07 16:24:17.954328+00'),
	(18, 253696987362463, '🐦', NULL, 1, '2026-12-07 16:24:17.983+00');


--
-- Data for Name: user_features; Type: TABLE DATA; Schema: public; Owner: -
--



--
-- Data for Name: user_profiles; Type: TABLE DATA; Schema: public; Owner: -
--



--
-- Data for Name: user_verifications; Type: TABLE DATA; Schema: public; Owner: -
--



--
-- Data for Name: verification_announcements; Type: TABLE DATA; Schema: public; Owner: -
--



--
-- Data for Name: verification_requests; Type: TABLE DATA; Schema: public; Owner: -
--



--
-- Data for Name: daily_stats; Type: TABLE DATA; Schema: stats; Owner: -
--



--
-- Name: apns_voip_tokens_id_seq; Type: SEQUENCE SET; Schema: public; Owner: -
--

SELECT pg_catalog.setval('public.apns_voip_tokens_id_seq', 1, false);


--
-- Name: bookmarks_id_seq; Type: SEQUENCE SET; Schema: public; Owner: -
--

SELECT pg_catalog.setval('public.bookmarks_id_seq', 1, false);


--
-- Name: conversation_invite_links_id_seq; Type: SEQUENCE SET; Schema: public; Owner: -
--

SELECT pg_catalog.setval('public.conversation_invite_links_id_seq', 1, false);


--
-- Name: conversation_participants_id_seq; Type: SEQUENCE SET; Schema: public; Owner: -
--

SELECT pg_catalog.setval('public.conversation_participants_id_seq', 5, true);


--
-- Name: dm_blocks_id_seq; Type: SEQUENCE SET; Schema: public; Owner: -
--

SELECT pg_catalog.setval('public.dm_blocks_id_seq', 1, false);


--
-- Name: email_tokens_id_seq; Type: SEQUENCE SET; Schema: public; Owner: -
--

SELECT pg_catalog.setval('public.email_tokens_id_seq', 1, false);


--
-- Name: event_rsvps_id_seq; Type: SEQUENCE SET; Schema: public; Owner: -
--

SELECT pg_catalog.setval('public.event_rsvps_id_seq', 5, true);


--
-- Name: expo_push_subscriptions_id_seq; Type: SEQUENCE SET; Schema: public; Owner: -
--

SELECT pg_catalog.setval('public.expo_push_subscriptions_id_seq', 1, false);


--
-- Name: group_bots_id_seq; Type: SEQUENCE SET; Schema: public; Owner: -
--

SELECT pg_catalog.setval('public.group_bots_id_seq', 1, false);


--
-- Name: group_creation_requests_id_seq; Type: SEQUENCE SET; Schema: public; Owner: -
--

SELECT pg_catalog.setval('public.group_creation_requests_id_seq', 1, false);


--
-- Name: group_invite_links_id_seq; Type: SEQUENCE SET; Schema: public; Owner: -
--

SELECT pg_catalog.setval('public.group_invite_links_id_seq', 1, false);


--
-- Name: group_notification_overrides_id_seq; Type: SEQUENCE SET; Schema: public; Owner: -
--

SELECT pg_catalog.setval('public.group_notification_overrides_id_seq', 1, false);


--
-- Name: group_stat_snapshots_id_seq; Type: SEQUENCE SET; Schema: public; Owner: -
--

SELECT pg_catalog.setval('public.group_stat_snapshots_id_seq', 1, false);


--
-- Name: held_conversation_joins_id_seq; Type: SEQUENCE SET; Schema: public; Owner: -
--

SELECT pg_catalog.setval('public.held_conversation_joins_id_seq', 1, false);


--
-- Name: held_joins_id_seq; Type: SEQUENCE SET; Schema: public; Owner: -
--

SELECT pg_catalog.setval('public.held_joins_id_seq', 1, false);


--
-- Name: invites_id_seq; Type: SEQUENCE SET; Schema: public; Owner: -
--

SELECT pg_catalog.setval('public.invites_id_seq', 3, true);


--
-- Name: message_reactions_id_seq; Type: SEQUENCE SET; Schema: public; Owner: -
--

SELECT pg_catalog.setval('public.message_reactions_id_seq', 1, false);


--
-- Name: messages_id_tick; Type: SEQUENCE SET; Schema: public; Owner: -
--

SELECT pg_catalog.setval('public.messages_id_tick', 4, true);


--
-- Name: notification_email_batches_id_seq; Type: SEQUENCE SET; Schema: public; Owner: -
--

SELECT pg_catalog.setval('public.notification_email_batches_id_seq', 1, false);


--
-- Name: notification_preferences_id_seq; Type: SEQUENCE SET; Schema: public; Owner: -
--

SELECT pg_catalog.setval('public.notification_preferences_id_seq', 1, false);


--
-- Name: pending_notification_emails_id_seq; Type: SEQUENCE SET; Schema: public; Owner: -
--

SELECT pg_catalog.setval('public.pending_notification_emails_id_seq', 7, true);


--
-- Name: poll_options_id_seq; Type: SEQUENCE SET; Schema: public; Owner: -
--

SELECT pg_catalog.setval('public.poll_options_id_seq', 3, true);


--
-- Name: post_reads_id_seq; Type: SEQUENCE SET; Schema: public; Owner: -
--

SELECT pg_catalog.setval('public.post_reads_id_seq', 10, true);


--
-- Name: push_subscriptions_id_seq; Type: SEQUENCE SET; Schema: public; Owner: -
--

SELECT pg_catalog.setval('public.push_subscriptions_id_seq', 1, false);


--
-- Name: reactions_id_seq; Type: SEQUENCE SET; Schema: public; Owner: -
--

SELECT pg_catalog.setval('public.reactions_id_seq', 18, true);


--
-- Name: signup_requests_id_seq; Type: SEQUENCE SET; Schema: public; Owner: -
--

SELECT pg_catalog.setval('public.signup_requests_id_seq', 1, false);


--
-- Name: theta_verifications_id_seq; Type: SEQUENCE SET; Schema: public; Owner: -
--

SELECT pg_catalog.setval('public.theta_verifications_id_seq', 1, false);


--
-- Name: user_emoji_frequencies_id_seq; Type: SEQUENCE SET; Schema: public; Owner: -
--

SELECT pg_catalog.setval('public.user_emoji_frequencies_id_seq', 18, true);


--
-- Name: user_profiles_id_seq; Type: SEQUENCE SET; Schema: public; Owner: -
--

SELECT pg_catalog.setval('public.user_profiles_id_seq', 1, false);


--
-- Name: verification_announcements_id_seq; Type: SEQUENCE SET; Schema: public; Owner: -
--

SELECT pg_catalog.setval('public.verification_announcements_id_seq', 1, false);


--
-- PostgreSQL database dump complete
--


