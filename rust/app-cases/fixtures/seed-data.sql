-- The replay snapshot's DATA: backend/tools/seed-local plus
-- rust/scripts/replay/make-fixtures.ts, dumped by make-snapshot.sh.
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
	(595734218073218, NULL, '29c2bc886e7b310eb0f1239f53939e338cb72033', 'replay-referater-1.pdf', '/uploads/replay/replay-referater-1.pdf', NULL, NULL, 1000, NULL, NULL, NULL, NULL, '2026-12-07 13:43:31.846841+00', '2026-12-07 13:43:31.846841+00', 'legacy', NULL, 'ready', 'local', NULL, NULL, NULL, NULL, NULL, NULL, NULL),
	(284981478507742, NULL, '4861999b61dd42ff1139657806101d9c1c05dff6', 'replay-referater-2.pdf', '/uploads/replay/replay-referater-2.pdf', NULL, NULL, 2000, NULL, NULL, NULL, NULL, '2026-12-07 13:43:31.846841+00', '2026-12-07 13:43:31.846841+00', 'legacy', NULL, 'ready', 'local', NULL, NULL, NULL, NULL, NULL, NULL, NULL),
	(828953151685710, NULL, '7e4d8d24fb1248ad6ee9210fd04302b820b82dc6', 'replay-vagtplaner-1.pdf', '/uploads/replay/replay-vagtplaner-1.pdf', NULL, NULL, 1000, NULL, NULL, NULL, NULL, '2026-12-07 13:43:31.846841+00', '2026-12-07 13:43:31.846841+00', 'legacy', NULL, 'ready', 'local', NULL, NULL, NULL, NULL, NULL, NULL, NULL);


--
-- Data for Name: users; Type: TABLE DATA; Schema: public; Owner: -
--

INSERT INTO public.users (id, email, password_algorithm, password_hash, legacy_password_salt, legacy_password_iterations, password_changed_at, avatar_upload_id, active, staged, admin, moderator, suspended_at, suspended_till, last_seen_at, deleted_at, created_at, updated_at, first_name, last_name, is_bot, locale, can_invite, invited_by_id, invite_link_id, welcomed_at, theme, review_account, text_size, bold_text, high_contrast, dm_strangers_revoked) VALUES
	(567254309459191, 'mette@theta.test', 'argon2id', '$argon2id$v=19$m=65536,t=3,p=4$JHvWRQCvATLrFSrMTbbhew$7/Vtx11Z9I8Dt0BMtUiw3vLlWo6J++MVwmZb1us3pcg', NULL, NULL, '2026-12-07 13:43:29.889824+00', NULL, true, false, false, false, NULL, NULL, '2026-12-07 13:43:29.966+00', NULL, '2026-12-07 13:43:29.889824+00', '2026-12-07 13:43:29.966+00', 'Mette', 'Jensen', false, NULL, true, NULL, NULL, NULL, NULL, false, NULL, NULL, NULL, false),
	(613384468505798, 'jens@theta.test', 'argon2id', '$argon2id$v=19$m=65536,t=3,p=4$JHvWRQCvATLrFSrMTbbhew$7/Vtx11Z9I8Dt0BMtUiw3vLlWo6J++MVwmZb1us3pcg', NULL, NULL, '2026-12-07 13:43:29.999923+00', NULL, true, false, false, false, NULL, NULL, '2026-12-07 13:43:30.043+00', NULL, '2026-12-07 13:43:29.999923+00', '2026-12-07 13:43:30.043+00', 'Jens', 'Nielsen', false, NULL, true, NULL, NULL, NULL, NULL, false, NULL, NULL, NULL, false),
	(203295283606547, 'anne@theta.test', 'argon2id', '$argon2id$v=19$m=65536,t=3,p=4$JHvWRQCvATLrFSrMTbbhew$7/Vtx11Z9I8Dt0BMtUiw3vLlWo6J++MVwmZb1us3pcg', NULL, NULL, '2026-12-07 13:43:30.054402+00', NULL, true, false, false, false, NULL, NULL, '2026-12-07 13:43:30.104+00', NULL, '2026-12-07 13:43:30.054402+00', '2026-12-07 13:43:30.104+00', 'Anne', 'Larsen', false, NULL, true, NULL, NULL, NULL, NULL, false, NULL, NULL, NULL, false),
	(129839559312542, 'ole@theta.test', 'argon2id', '$argon2id$v=19$m=65536,t=3,p=4$JHvWRQCvATLrFSrMTbbhew$7/Vtx11Z9I8Dt0BMtUiw3vLlWo6J++MVwmZb1us3pcg', NULL, NULL, '2026-12-07 13:43:30.113818+00', NULL, true, false, false, false, NULL, NULL, '2026-12-07 13:43:30.155+00', NULL, '2026-12-07 13:43:30.113818+00', '2026-12-07 13:43:30.155+00', 'Ole', 'Pedersen', false, NULL, true, NULL, NULL, NULL, NULL, false, NULL, NULL, NULL, false),
	(612529078498340, 'soeren@theta.test', 'argon2id', '$argon2id$v=19$m=65536,t=3,p=4$JHvWRQCvATLrFSrMTbbhew$7/Vtx11Z9I8Dt0BMtUiw3vLlWo6J++MVwmZb1us3pcg', NULL, NULL, '2026-12-07 13:43:30.164005+00', NULL, true, false, false, false, NULL, NULL, '2026-12-07 13:43:30.205+00', NULL, '2026-12-07 13:43:30.164005+00', '2026-12-07 13:43:30.206+00', 'Søren', 'Madsen', false, NULL, true, NULL, NULL, NULL, NULL, false, NULL, NULL, NULL, false),
	(420347805988070, 'karin@theta.test', 'argon2id', '$argon2id$v=19$m=65536,t=3,p=4$JHvWRQCvATLrFSrMTbbhew$7/Vtx11Z9I8Dt0BMtUiw3vLlWo6J++MVwmZb1us3pcg', NULL, NULL, '2026-12-07 13:43:30.215236+00', NULL, true, false, true, false, NULL, NULL, '2026-12-07 13:43:30.258+00', NULL, '2026-12-07 13:43:30.215236+00', '2026-12-07 13:43:30.258+00', 'Karin', 'Holm', false, NULL, true, NULL, NULL, NULL, NULL, false, NULL, NULL, NULL, false);


--
-- Data for Name: apns_voip_tokens; Type: TABLE DATA; Schema: public; Owner: -
--



--
-- Data for Name: groups; Type: TABLE DATA; Schema: public; Owner: -
--

INSERT INTO public.groups (id, name, legacy_slug, description, parent_id, privacy_level, requires_approval, application_questions, cover_image_id, moderation_mode, group_type, hidden_tabs, allow_anonymous_posts, custom_emojis_enabled, custom_emojis_who_can_add, activity_pub_enabled, base_location, fb_source_group_id, fb_member_count, deleted_at, created_at, updated_at, documents_who_can_upload, allow_public_posts, location_lat, location_lng, audience, sidebar_cards, share_posts_in_chat, share_events_in_chat, who_can_invite, system_role) VALUES
	(670435248034895, 'Begivenheder uden gruppe', NULL, NULL, NULL, 'secret_group', false, '[]', NULL, 'flag_mode', NULL, '[]', false, false, 'admins_only', false, NULL, NULL, NULL, NULL, '2026-12-07 13:43:27.248509+00', '2026-12-07 13:43:27.248509+00', 'moderators_only', false, NULL, NULL, 'open', '[]', false, false, 'admins', 'event_host'),
	(760154783278244, 'Haveklubben Østerbro', NULL, 'Vi dyrker grøntsager, bytter stiklinger og hjælper hinanden med bedene i fælleshaven bag Sankt Kjelds Plads.', NULL, 'public_group', false, '[]', NULL, 'flag_mode', NULL, '[]', false, true, 'admins_only', false, NULL, NULL, NULL, NULL, '2026-12-07 13:43:30.270789+00', '2026-12-07 13:43:30.270789+00', 'moderators_only', true, NULL, NULL, 'open', '[]', false, false, 'admins', NULL),
	(162936746574903, 'Strikkecafé i Aarhus', NULL, 'Hver tirsdag på biblioteket. Alle niveauer er velkomne — tag dit eget garn med.', NULL, 'public_group', false, '[]', NULL, 'flag_mode', NULL, '[]', false, true, 'admins_only', false, NULL, NULL, NULL, NULL, '2026-12-07 13:43:30.320598+00', '2026-12-07 13:43:30.320598+00', 'moderators_only', true, NULL, NULL, 'open', '[]', false, false, 'admins', NULL),
	(345021995418695, 'Løbeklubben Valby', NULL, 'Rolige ture i Valbyparken og rundt om Damhussøen. Vi venter på hinanden.', NULL, 'public_group', false, '[]', NULL, 'flag_mode', NULL, '[]', false, true, 'admins_only', false, NULL, NULL, NULL, NULL, '2026-12-07 13:43:30.347272+00', '2026-12-07 13:43:30.347272+00', 'moderators_only', true, NULL, NULL, 'open', '[]', false, false, 'admins', NULL),
	(394905405064438, 'Planlægning af sommerfesten', NULL, 'Hemmelig gruppe — festen skal være en overraskelse for resten af klubben.', NULL, 'secret_group', true, '[]', NULL, 'flag_mode', NULL, '[]', false, true, 'admins_only', false, NULL, NULL, NULL, NULL, '2026-12-07 13:43:30.371931+00', '2026-12-07 13:43:30.371931+00', 'moderators_only', true, NULL, NULL, 'open', '[]', false, false, 'admins', NULL),
	(286965799437461, 'Digitale frivillige', NULL, 'Vi hjælper medlemmerne i gang med Theta. Spørgsmål og erfaringer deles her.', NULL, 'private_group', true, '[]', NULL, 'flag_mode', NULL, '[]', false, true, 'admins_only', false, NULL, NULL, NULL, NULL, '2026-12-07 13:43:30.392057+00', '2026-12-07 13:43:30.392057+00', 'moderators_only', true, NULL, NULL, 'open', '[]', false, false, 'admins', NULL),
	(889830505899109, 'Fuglekiggere på Amager', NULL, 'Ture på Vestamager og i Kalvebod Fælled. Kikkert kan lånes.', NULL, 'public_group', false, '[]', NULL, 'flag_mode', NULL, '[]', false, true, 'admins_only', false, NULL, NULL, NULL, NULL, '2026-12-07 13:43:30.413337+00', '2026-12-07 13:43:30.413337+00', 'moderators_only', true, NULL, NULL, 'open', '[]', false, false, 'admins', NULL),
	(624515960411171, 'Bestyrelsen', NULL, 'Bestyrelsens arbejdsrum: referater, budget og beslutninger.', 760154783278244, 'private_group', true, '[]', NULL, 'flag_mode', NULL, '[]', false, true, 'admins_only', false, NULL, NULL, NULL, NULL, '2026-12-07 13:43:30.434853+00', '2026-12-07 13:43:30.434853+00', 'moderators_only', true, NULL, NULL, 'members_only', '[]', false, false, 'admins', NULL);


--
-- Data for Name: broadcasts; Type: TABLE DATA; Schema: public; Owner: -
--



--
-- Data for Name: connected_apps; Type: TABLE DATA; Schema: public; Owner: -
--



--
-- Data for Name: events; Type: TABLE DATA; Schema: public; Owner: -
--

INSERT INTO public.events (id, author_id, title, description, location, location_url, starts_at, ends_at, cover_image_id, capacity, is_private, reminded_at, cancelled_at, deleted_at, created_at, updated_at, description_html, description_blocks, is_public, open_signup, signup_group_id, faq, host_group_id, invite_only, request_question, location_lat, location_lng, location_address, series_id, series_repeat, groupless, listed) VALUES
	(288582671271047, 129839559312542, 'Fælles løbetur rundt om Damhussøen', 'Vi løber i roligt tempo, ca. 5 km. Mødested ved Damhuskroen.', 'Damhuskroen, Roskildevej 339, 2610 Rødovre', NULL, '2026-12-11 09:00:00+00', '2026-12-11 10:30:00+00', NULL, NULL, false, NULL, NULL, NULL, '2026-12-07 13:43:31.253629+00', '2026-12-07 13:43:31.253629+00', '<p>Vi løber i roligt tempo, ca. 5 km. Mødested ved Damhuskroen.</p>', '[{"type": "paragraph", "content": [{"text": "Vi løber i roligt tempo, ca. 5 km. Mødested ved Damhuskroen.", "type": "text"}]}]', false, false, NULL, '[]', NULL, false, NULL, NULL, NULL, NULL, NULL, NULL, false, false),
	(511220948182194, 203295283606547, 'Strik og kaffe', 'Vores faste tirsdagsaften. Kaffen er gratis, kagen koster 10 kr.', 'Dokk1, Hack Kampmanns Plads 2, 8000 Aarhus C', NULL, '2026-12-15 18:00:00+00', '2026-12-15 20:00:00+00', NULL, NULL, false, NULL, NULL, NULL, '2026-12-07 13:43:31.427848+00', '2026-12-07 13:43:31.427848+00', '<p>Vores faste tirsdagsaften. Kaffen er gratis, kagen koster 10 kr.</p>', '[{"type": "paragraph", "content": [{"text": "Vores faste tirsdagsaften. Kaffen er gratis, kagen koster 10 kr.", "type": "text"}]}]', false, false, NULL, '[]', NULL, false, NULL, NULL, NULL, NULL, NULL, NULL, false, false);


--
-- Data for Name: posts; Type: TABLE DATA; Schema: public; Owner: -
--

INSERT INTO public.posts (id, container_type, container_id, group_id, parent_id, author_id, body_raw, body_html, is_anonymous, title, broadcast_id, bumped_at, reply_count, pinned_at, edited_at, hidden_at, hidden_reason, deleted_at, deleted_by_id, created_at, updated_at, published_at, dismissed_link_preview_url, body_blocks, is_public, via_app_id, event_id, staff_hidden_at) VALUES
	(871049438704852, 'group', 760154783278244, 760154783278244, 759131633771557, 613384468505798, 'Jeg tager gerne æbletræerne. Har nogen en ordentlig grensaks?', '<p>Jeg tager gerne æbletræerne. Har nogen en ordentlig grensaks?</p>', false, NULL, NULL, '2026-12-07 11:13:30.682627+00', 0, NULL, NULL, NULL, NULL, NULL, NULL, '2026-12-07 11:13:30.682627+00', '2026-12-07 13:43:30.64541+00', '2026-12-07 11:13:30.682627+00', NULL, '[{"type": "paragraph", "content": [{"text": "Jeg tager gerne æbletræerne. Har nogen en ordentlig grensaks?", "type": "text"}]}]', false, NULL, NULL, NULL),
	(772955258295322, 'group', 760154783278244, 760154783278244, 871049438704852, 129839559312542, 'Jeg har en, du kan låne. Den ligger i skuret.', '<p>Jeg har en, du kan låne. Den ligger i skuret.</p>', false, NULL, NULL, '2026-12-07 11:43:30.737865+00', 0, NULL, NULL, NULL, NULL, NULL, NULL, '2026-12-07 11:43:30.737865+00', '2026-12-07 13:43:30.704599+00', '2026-12-07 11:43:30.737865+00', NULL, '[{"type": "paragraph", "content": [{"text": "Jeg har en, du kan låne. Den ligger i skuret.", "type": "text"}]}]', false, NULL, NULL, NULL),
	(683266529911964, 'group', 760154783278244, 760154783278244, 759131633771557, 203295283606547, 'Jeg kan desværre kun om søndagen, men så kommer jeg med kage 🍰', '<p>Jeg kan desværre kun om søndagen, men så kommer jeg med kage 🍰</p>', false, NULL, NULL, '2026-12-07 12:43:30.771735+00', 0, NULL, NULL, NULL, NULL, NULL, NULL, '2026-12-07 12:43:30.771735+00', '2026-12-07 13:43:30.740204+00', '2026-12-07 12:43:30.771735+00', NULL, '[{"type": "paragraph", "content": [{"text": "Jeg kan desværre kun om søndagen, men så kommer jeg med kage 🍰", "type": "text"}]}]', false, NULL, NULL, NULL),
	(759131633771557, 'group', 760154783278244, 760154783278244, NULL, 567254309459191, 'Hej alle sammen! Foråret er på vej, og bedene trænger til en kærlig hånd.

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
<p>Der er kaffe og kage bagefter. Stem på datoen herunder.</p>', false, 'Arbejdsdag i haven', NULL, '2026-12-07 12:43:30.772969+00', 3, NULL, NULL, NULL, NULL, NULL, NULL, '2026-12-07 10:43:30.504193+00', '2026-12-07 13:43:30.454074+00', '2026-12-07 10:43:30.504193+00', NULL, '[{"type": "paragraph", "content": [{"text": "Hej alle sammen! Foråret er på vej, og bedene trænger til en kærlig hånd.", "type": "text"}]}, {"type": "paragraph", "content": [{"text": "Vi mødes ved redskabsskuret og tager det i tre hold:", "type": "text"}]}, {"type": "list", "items": [[{"type": "paragraph", "content": [{"text": "Lugning af krydderurtebedet", "type": "text"}]}], [{"type": "paragraph", "content": [{"text": "Beskæring af æbletræerne", "type": "text"}]}], [{"type": "paragraph", "content": [{"text": "Oprydning i kompostbunkerne", "type": "text"}]}]], "ordered": false}, {"type": "paragraph", "content": [{"text": "Der er kaffe og kage bagefter. Stem på datoen herunder.", "type": "text"}]}]', false, NULL, NULL, NULL),
	(210459203851492, 'group', 760154783278244, 760154783278244, 771281458926617, 567254309459191, 'Ja tak! Jeg har tre ekstra tomater af sorten Gardener''s Delight.', '<p>Ja tak! Jeg har tre ekstra tomater af sorten Gardener’s Delight.</p>', false, NULL, NULL, '2026-12-06 19:43:30.851071+00', 0, NULL, NULL, NULL, NULL, NULL, NULL, '2026-12-06 19:43:30.851071+00', '2026-12-07 13:43:30.823254+00', '2026-12-06 19:43:30.851071+00', NULL, '[{"type": "paragraph", "content": [{"text": "Ja tak! Jeg har tre ekstra tomater af sorten Gardener’s Delight.", "type": "text"}]}]', false, NULL, NULL, NULL),
	(771281458926617, 'group', 760154783278244, 760154783278244, NULL, 612529078498340, 'Nogen der vil bytte squashplanter for tomatplanter? Jeg har sået alt for mange 😅', '<p>Nogen der vil bytte squashplanter for tomatplanter? Jeg har sået alt for mange 😅</p>', false, NULL, NULL, '2026-12-06 19:43:30.852378+00', 1, NULL, NULL, NULL, NULL, NULL, NULL, '2026-12-06 17:43:30.794546+00', '2026-12-07 13:43:30.776584+00', '2026-12-06 17:43:30.794546+00', NULL, '[{"type": "paragraph", "content": [{"text": "Nogen der vil bytte squashplanter for tomatplanter? Jeg har sået alt for mange 😅", "type": "text"}]}]', false, NULL, NULL, NULL),
	(191121151915137, 'group', 760154783278244, 760154783278244, NULL, 129839559312542, 'Vi gentager succesen fra sidste år med fællesspisning i haven. Alle tager en ret med, og vi sørger for borde, bænke og lys. Skriv hvis du vil hjælpe med opstilling — @[567254309459191] har allerede sagt ja til at stå for musikken.', '<p>Vi gentager succesen fra sidste år med fællesspisning i haven. Alle tager en ret med, og vi sørger for borde, bænke og lys. Skriv hvis du vil hjælpe med opstilling — <a href="/profil/567254309459191" class="mention" data-user-id="567254309459191">@Mette Jensen</a> har allerede sagt ja til at stå for musikken.</p>', false, 'Fællesspisningsarrangementet i juni', NULL, '2026-12-04 15:43:30.914395+00', 0, NULL, NULL, NULL, NULL, NULL, NULL, '2026-12-04 15:43:30.877341+00', '2026-12-07 13:43:30.855915+00', '2026-12-04 15:43:30.877341+00', NULL, '[{"type": "paragraph", "content": [{"text": "Vi gentager succesen fra sidste år med fællesspisning i haven. Alle tager en ret med, og vi sørger for borde, bænke og lys. Skriv hvis du vil hjælpe med opstilling — ", "type": "text"}, {"name": "Mette Jensen", "type": "mention", "userId": 567254309459191}, {"text": " har allerede sagt ja til at stå for musikken.", "type": "text"}]}]', false, NULL, NULL, NULL),
	(696667530941492, 'group', 624515960411171, 624515960411171, 962338075129042, 613384468505798, 'Tak for referatet. Ingen rettelser herfra.', '<p>Tak for referatet. Ingen rettelser herfra.</p>', false, NULL, NULL, '2026-12-06 09:43:30.965289+00', 0, NULL, NULL, NULL, NULL, NULL, NULL, '2026-12-06 09:43:30.965289+00', '2026-12-07 13:43:30.936735+00', '2026-12-06 09:43:30.965289+00', NULL, '[{"type": "paragraph", "content": [{"text": "Tak for referatet. Ingen rettelser herfra.", "type": "text"}]}]', false, NULL, NULL, NULL),
	(200693808174109, 'group', 889830505899109, 889830505899109, NULL, 612529078498340, 'Vi så både rørhøg og skeheje på søndagens tur. Næste tur bliver i maj — følg med her.', '<p>Vi så både rørhøg og skeheje på søndagens tur. Næste tur bliver i maj — følg med her.</p>', false, 'Tur til Kalvebod Fælled', NULL, '2026-12-03 19:43:31.24924+00', 0, NULL, NULL, NULL, NULL, NULL, NULL, '2026-12-03 19:43:31.236988+00', '2026-12-07 13:43:31.226534+00', '2026-12-03 19:43:31.236988+00', NULL, '[{"type": "paragraph", "content": [{"text": "Vi så både rørhøg og skeheje på søndagens tur. Næste tur bliver i maj — følg med her.", "type": "text"}]}]', false, NULL, NULL, NULL),
	(529480457348266, 'group', 345021995418695, 345021995418695, NULL, 129839559312542, 'Ny begivenhed: **Fælles løbetur rundt om Damhussøen**

fredag den 11. december 2026 kl. 10.00

[Se begivenheden](https://app.theta.dk/begivenheder/288582671271047)', '<p>Ny begivenhed: <strong>Fælles løbetur rundt om Damhussøen</strong></p>
<p>fredag den 11. december 2026 kl. 10.00</p>
<p><a href="https://app.theta.dk/begivenheder/288582671271047" rel="nofollow ugc noopener" target="_blank">Se begivenheden</a></p>', false, NULL, NULL, '2026-12-07 13:43:31.253629+00', 0, NULL, NULL, NULL, NULL, NULL, NULL, '2026-12-07 13:43:31.253629+00', '2026-12-07 13:43:31.253629+00', '2026-12-07 13:43:31.253629+00', NULL, '[{"type": "paragraph", "content": [{"text": "Ny begivenhed: ", "type": "text"}, {"type": "strong", "content": [{"text": "Fælles løbetur rundt om Damhussøen", "type": "text"}]}]}, {"type": "paragraph", "content": [{"text": "fredag den 11. december 2026 kl. 10.00", "type": "text"}]}, {"type": "paragraph", "content": [{"href": "https://app.theta.dk/begivenheder/288582671271047", "type": "link", "content": [{"text": "Se begivenheden", "type": "text"}]}]}]', false, NULL, 288582671271047, NULL),
	(699764630307943, 'group', 162936746574903, 162936746574903, NULL, 203295283606547, 'Ny begivenhed: **Strik og kaffe**

tirsdag den 15. december 2026 kl. 19.00

[Se begivenheden](https://app.theta.dk/begivenheder/511220948182194)', '<p>Ny begivenhed: <strong>Strik og kaffe</strong></p>
<p>tirsdag den 15. december 2026 kl. 19.00</p>
<p><a href="https://app.theta.dk/begivenheder/511220948182194" rel="nofollow ugc noopener" target="_blank">Se begivenheden</a></p>', false, NULL, NULL, '2026-12-07 13:43:31.427848+00', 0, NULL, NULL, NULL, NULL, NULL, NULL, '2026-12-07 13:43:31.427848+00', '2026-12-07 13:43:31.427848+00', '2026-12-07 13:43:31.427848+00', NULL, '[{"type": "paragraph", "content": [{"text": "Ny begivenhed: ", "type": "text"}, {"type": "strong", "content": [{"text": "Strik og kaffe", "type": "text"}]}]}, {"type": "paragraph", "content": [{"text": "tirsdag den 15. december 2026 kl. 19.00", "type": "text"}]}, {"type": "paragraph", "content": [{"href": "https://app.theta.dk/begivenheder/511220948182194", "type": "link", "content": [{"text": "Se begivenheden", "type": "text"}]}]}]', false, NULL, 511220948182194, NULL),
	(962338075129042, 'group', 624515960411171, 624515960411171, NULL, 567254309459191, 'Kort referat:

1. Budgettet for næste år er godkendt.
2. Vi søger kommunen om et nyt redskabsskur.
3. Næste møde er den første mandag i måneden.

Sig til, hvis I har rettelser.', '<p>Kort referat:</p>
<ol>
<li>Budgettet for næste år er godkendt.</li>
<li>Vi søger kommunen om et nyt redskabsskur.</li>
<li>Næste møde er den første mandag i måneden.</li>
</ol>
<p>Sig til, hvis I har rettelser.</p>', false, 'Referat fra bestyrelsesmødet', NULL, '2026-12-06 09:43:30.966598+00', 1, NULL, NULL, NULL, NULL, NULL, NULL, '2026-12-06 07:43:30.933379+00', '2026-12-07 13:43:30.917765+00', '2026-12-06 07:43:30.933379+00', NULL, '[{"type": "paragraph", "content": [{"text": "Kort referat:", "type": "text"}]}, {"type": "list", "items": [[{"type": "paragraph", "content": [{"text": "Budgettet for næste år er godkendt.", "type": "text"}]}], [{"type": "paragraph", "content": [{"text": "Vi søger kommunen om et nyt redskabsskur.", "type": "text"}]}], [{"type": "paragraph", "content": [{"text": "Næste møde er den første mandag i måneden.", "type": "text"}]}]], "ordered": true}, {"type": "paragraph", "content": [{"text": "Sig til, hvis I har rettelser.", "type": "text"}]}]', false, NULL, NULL, NULL),
	(181197512914104, 'group', 162936746574903, 162936746574903, 880488645940320, 420347805988070, 'Tak! Den tog kun tre aftener 🧶', '<p>Tak! Den tog kun tre aftener 🧶</p>', false, NULL, NULL, '2026-12-07 06:43:31.034691+00', 0, NULL, NULL, NULL, NULL, NULL, NULL, '2026-12-07 06:43:31.034691+00', '2026-12-07 13:43:31.013793+00', '2026-12-07 06:43:31.034691+00', NULL, '[{"type": "paragraph", "content": [{"text": "Tak! Den tog kun tre aftener 🧶", "type": "text"}]}]', false, NULL, NULL, NULL),
	(312390387307610, 'group', 162936746574903, 162936746574903, 880488645940320, 567254309459191, 'Den er så fin. Jeg vil gerne have en kopi af mønsteret.', '<p>Den er så fin. Jeg vil gerne have en kopi af mønsteret.</p>', false, NULL, NULL, '2026-12-07 07:43:31.055299+00', 0, NULL, NULL, NULL, NULL, NULL, NULL, '2026-12-07 07:43:31.055299+00', '2026-12-07 13:43:31.03743+00', '2026-12-07 07:43:31.055299+00', NULL, '[{"type": "paragraph", "content": [{"text": "Den er så fin. Jeg vil gerne have en kopi af mønsteret.", "type": "text"}]}]', false, NULL, NULL, NULL),
	(880488645940320, 'group', 162936746574903, 162936746574903, NULL, 203295283606547, 'Se lige den hue, Karin strikkede færdig i går! Mønsteret hedder "Bølgen" og er gratis — jeg tager en udskrift med på tirsdag.', '<p>Se lige den hue, Karin strikkede færdig i går! Mønsteret hedder “Bølgen” og er gratis — jeg tager en udskrift med på tirsdag.</p>', false, NULL, NULL, '2026-12-07 07:43:31.056552+00', 2, NULL, NULL, NULL, NULL, NULL, NULL, '2026-12-07 05:43:30.985426+00', '2026-12-07 13:43:30.970131+00', '2026-12-07 05:43:30.985426+00', NULL, '[{"type": "paragraph", "content": [{"text": "Se lige den hue, Karin strikkede færdig i går! Mønsteret hedder “Bølgen” og er gratis — jeg tager en udskrift med på tirsdag.", "type": "text"}]}]', false, NULL, NULL, NULL),
	(483170892518463, 'group', 162936746574903, 162936746574903, 278069302875200, 203295283606547, 'Det viser jeg dig gerne på tirsdag. Tricket er at tage maskerne et halvt led inde.', '<p>Det viser jeg dig gerne på tirsdag. Tricket er at tage maskerne et halvt led inde.</p>', false, NULL, NULL, '2026-12-05 13:43:31.093797+00', 0, NULL, NULL, NULL, NULL, NULL, NULL, '2026-12-05 13:43:31.093797+00', '2026-12-07 13:43:31.078203+00', '2026-12-05 13:43:31.093797+00', NULL, '[{"type": "paragraph", "content": [{"text": "Det viser jeg dig gerne på tirsdag. Tricket er at tage maskerne et halvt led inde.", "type": "text"}]}]', false, NULL, NULL, NULL),
	(278069302875200, 'group', 162936746574903, 162936746574903, NULL, 567254309459191, 'Er der nogen, der kan hjælpe mig med at samle masker op langs kanten? Jeg får altid huller.', '<p>Er der nogen, der kan hjælpe mig med at samle masker op langs kanten? Jeg får altid huller.</p>', false, NULL, NULL, '2026-12-05 13:43:31.094946+00', 1, NULL, NULL, NULL, NULL, NULL, NULL, '2026-12-05 11:43:31.075884+00', '2026-12-07 13:43:31.059742+00', '2026-12-05 11:43:31.075884+00', NULL, '[{"type": "paragraph", "content": [{"text": "Er der nogen, der kan hjælpe mig med at samle masker op langs kanten? Jeg får altid huller.", "type": "text"}]}]', false, NULL, NULL, NULL),
	(933343712154698, 'group', 345021995418695, 345021995418695, 134588541215961, 613384468505798, 'Mine sko er stadig ikke tørre 😄', '<p>Mine sko er stadig ikke tørre 😄</p>', false, NULL, NULL, '2026-12-07 02:43:31.155796+00', 0, NULL, NULL, NULL, NULL, NULL, NULL, '2026-12-07 02:43:31.155796+00', '2026-12-07 13:43:31.14137+00', '2026-12-07 02:43:31.155796+00', NULL, '[{"type": "paragraph", "content": [{"text": "Mine sko er stadig ikke tørre 😄", "type": "text"}]}]', false, NULL, NULL, NULL),
	(134588541215961, 'group', 345021995418695, 345021995418695, NULL, 129839559312542, 'Godt løbet i morges, alle sammen! 7 km i regnvejr — I er seje. 💪', '<p>Godt løbet i morges, alle sammen! 7 km i regnvejr — I er seje. 💪</p>', false, NULL, NULL, '2026-12-07 02:43:31.156984+00', 1, NULL, NULL, NULL, NULL, NULL, NULL, '2026-12-07 01:43:31.108286+00', '2026-12-07 13:43:31.097774+00', '2026-12-07 01:43:31.108286+00', NULL, '[{"type": "paragraph", "content": [{"text": "Godt løbet i morges, alle sammen! 7 km i regnvejr — I er seje. 💪", "type": "text"}]}]', false, NULL, NULL, NULL),
	(953736676865112, 'group', 394905405064438, 394905405064438, 247743608054827, 567254309459191, 'Jeg tager pynten og laver en playliste.', '<p>Jeg tager pynten og laver en playliste.</p>', false, NULL, NULL, '2026-12-05 22:43:31.185657+00', 0, NULL, NULL, NULL, NULL, NULL, NULL, '2026-12-05 22:43:31.185657+00', '2026-12-07 13:43:31.172105+00', '2026-12-05 22:43:31.185657+00', NULL, '[{"type": "paragraph", "content": [{"text": "Jeg tager pynten og laver en playliste.", "type": "text"}]}]', false, NULL, NULL, NULL),
	(247743608054827, 'group', 394905405064438, 394905405064438, NULL, 420347805988070, 'Vi skal finde ud af telt, mad og pynt. Skriv i kommentarerne, hvad du kan tage dig af.', '<p>Vi skal finde ud af telt, mad og pynt. Skriv i kommentarerne, hvad du kan tage dig af.</p>', false, 'Hvem tager sig af hvad?', NULL, '2026-12-05 22:43:31.18686+00', 1, NULL, NULL, NULL, NULL, NULL, NULL, '2026-12-05 21:43:31.170072+00', '2026-12-07 13:43:31.159951+00', '2026-12-05 21:43:31.170072+00', NULL, '[{"type": "paragraph", "content": [{"text": "Vi skal finde ud af telt, mad og pynt. Skriv i kommentarerne, hvad du kan tage dig af.", "type": "text"}]}]', false, NULL, NULL, NULL),
	(678344682742843, 'group', 286965799437461, 286965799437461, NULL, 420347805988070, 'Husk: når et medlem ringer og ikke kan logge ind, så spørg først, om de har opdateret appen. Det løser problemet i ni ud af ti tilfælde.', '<p>Husk: når et medlem ringer og ikke kan logge ind, så spørg først, om de har opdateret appen. Det løser problemet i ni ud af ti tilfælde.</p>', false, NULL, NULL, '2026-12-06 11:43:31.22359+00', 0, NULL, NULL, NULL, NULL, NULL, NULL, '2026-12-06 11:43:31.202606+00', '2026-12-07 13:43:31.189989+00', '2026-12-06 11:43:31.202606+00', NULL, '[{"type": "paragraph", "content": [{"text": "Husk: når et medlem ringer og ikke kan logge ind, så spørg først, om de har opdateret appen. Det løser problemet i ni ud af ti tilfælde.", "type": "text"}]}]', false, NULL, NULL, NULL);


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
	(120572821906481, 613384468505798, '2026-12-07 13:43:31.620943+00', 3, '2026-12-07 13:43:31.547563+00', '2026-12-07 13:43:31.625+00', NULL, 'local:v1:-ytlkJ_kWCa4s8OeHoQ6iSTAHrJ69J4Ctg0uESEikzxdt6Ve9seON7exr1S7fbZqjGfNNIMT1XgdwWAN', NULL, false),
	(803339480614104, 420347805988070, '2026-12-07 13:43:31.683089+00', 2, '2026-12-07 13:43:31.637911+00', '2026-12-07 13:43:31.688+00', NULL, 'local:v1:VHm-Z3wjG6hIZJfzY2rJXpuVMTkNzsddqOFPNB9Q0T4AMVs_5ulVXCK-lI5wXWvRnMbEXtDyqDg5IYeq', NULL, true);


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
	(184996621156000, 120572821906481, 1, 613384468505798, 'regular', NULL, 'dm1.n6Xngc2y90FUg6uqZgSvVMxJFetfduZCjlkNFIBmc7IFKMPGoREgUVenVCC2FaxAGPyXOypi4TvOorW_OKQj4JSthxXKT6KFhlDvT4K4A4b-FQU', 'dm1.LJaI7IM-H-5dnGpOUB7M80VYslO2GHZM608UrPxRn70cZTZsehv-Jk9gIvt5vMyw-QRbHgYBYzB-lsqIlKp7hNWppJLBFCKB-LadzRVOWteeSRaym4hZSg6O', NULL, NULL, NULL, '2026-12-07 13:43:31.547563+00', '2026-12-07 13:43:31.547563+00', '2026-12-07 13:43:31.547563+00', NULL, '{"enc": "dm1.uJ9cYjWcrQDv9lCLkU-kH37eqFOQGc24GU6Re7OdcM3hEYfGzrE_77zCmlecSsrZxyotYTWQ5O7gRz5DnwZe3l3eRmt1R0AqvjKP2c3l2NJBY665ePTkB0chtu2QwDipcPYGBhjPZ2T_w1soEPLZQSDYXClE8sHehK2E-YP39b2rhCxg0jeRDpfEva9e3kY"}', NULL, NULL, NULL, NULL, NULL),
	(184996621160501, 120572821906481, 2, 567254309459191, 'regular', NULL, 'dm1.OQtsyA3WAr38qAg1OO3pw4NkuS7FMyIYvLFUHteGRIOm3YgwD9yDR-rrO_zsaCfMqudZ4spesiEFfDhj-FVC3bxHSpBCXZrXDNE0OE-L9ayP', 'dm1.E164RvFd_jdCN5Gznr5LdnjqohtiDq63Jis24BUX0gcOAFVn84wCyBw0osn5kQ5S9Je3YxsDHa8AHLIRmBYCUteKBGeHwCrc-sHE12RR_nYJfkA6Zh5r3Q', NULL, NULL, NULL, '2026-12-07 13:43:31.599136+00', '2026-12-07 13:43:31.599136+00', '2026-12-07 13:43:31.599136+00', NULL, '{"enc": "dm1.vbrFWfDBMzv9AqnDy20GKcqK7NsEEpeK6DOLixLwuYR_hm-FWCgdY3cNFW8q2yP-f0DiwgDy-_Q9gLvMqw3YCJFsN7uDlComG_V739HC8f098TYCOsc5Vs2npKBJQJDA-VmNmu4DYm72BIsGCgMB4RKuABfC8B5azlACs3gSPdFigZ1Ir9ZHDG4A609f"}', NULL, NULL, NULL, NULL, NULL),
	(184996621162602, 120572821906481, 3, 613384468505798, 'regular', NULL, 'dm1.OFYidU2bXtz9M669w1HiUx9vuKpuugxWu726EPzUASa2eM8_iAZiMJmOjGGOlbNZvuVNaPQzE_NyT57qtyp84e50rvVWsQ', 'dm1.Y7TQ41SUsK8JCctPZRQvik90AOhFsYTiyxvUeMV9d6L57E4zFRcSSBD4eFbTvwlRmy7ElFxW6st4bVZSgj5UMAwVJDdwFPGsmpa6jF8', NULL, NULL, NULL, '2026-12-07 13:43:31.620943+00', '2026-12-07 13:43:31.620943+00', '2026-12-07 13:43:31.620943+00', NULL, '{"enc": "dm1.QUHtD8LHkZ0vgR5q1ywLS_Sm87O9uFIeGC1kI-DQnOaCC08gjPUlgX8IYGwBqU0CcXaall6t87E7h7z0GLx_kNN9_jCX37x5-Ngp8s6LCqRPqXqCH0GSGvIUkbmVUuc4gtN9rv7WbjAV05iaQJKHQjqgQRvSpPisd-hEADbNjLa2NA"}', NULL, NULL, NULL, NULL, NULL),
	(184996621164803, 803339480614104, 1, 420347805988070, 'regular', NULL, 'dm1.r8P-Ms5wJQomLEeOIuh5bmedfQy5k3TO_L4gD1K-RHGs84T43Bcga3g4GLhlGreGW7Q-5409wHL2z2fDNE2oB_49px6EvaYcn6B7iJYNWDMrKeDNHZdJZBrAIoATOXLgkqFfZA', 'dm1.tBrRuvTN5Kd_8-yOPqXUKyLTN0Vn4Egg4cXkuxBNt4bVxFTtF63Xa-LPj9hCY7h8uljHnlp420gY0ukbVAYDKeOIDvSaSlWLBW2snC8gIcRI8glbZx6x_8G-8q6HRZVG-jQod_opkjJstRM', NULL, NULL, NULL, '2026-12-07 13:43:31.637911+00', '2026-12-07 13:43:31.637911+00', '2026-12-07 13:43:31.637911+00', NULL, '{"enc": "dm1.U2yorFfwnLw9giQssFr7nt2A1D6AEWDa5EIlnVApEYqpGH-6vN0lG3zZ8vPuT0QVdG21iPn7c7BqTEVCSYpV_UPXpjq_X_VTXnZuO2NyMzJ-BTH9YQQK7YA6t4qJOXbBnXOSP26SmABoHC7lT1tZkUFmdsojdpnZMe5SEHlHrvWt3zc6S1S_-lXbhxN1-GXV_Pk9x77OK47IacHq6Zjusg"}', NULL, NULL, NULL, NULL, NULL),
	(184996621168804, 803339480614104, 2, 612529078498340, 'regular', NULL, 'dm1.rF0XHyKHFS7HXkVFw3viUh0ey5gp-pOsnoykbXRm9arMOikFHXyn1SmW9Q', 'dm1.ZK4JgwtuGX9exehRa138T-2cIMS-ozW82AArsiQTbzokmLz7k4Q3Nu1pdXyAbHvl9Yg', NULL, NULL, NULL, '2026-12-07 13:43:31.683089+00', '2026-12-07 13:43:31.683089+00', '2026-12-07 13:43:31.683089+00', NULL, '{"enc": "dm1.SElv6w7aUt6UWwaICOx-rIAVt-5EqYpTjFedG8wOl-Nvu1i4jDK4JEFE7Nbmaj14sV1Da85yfCDojUnVA_1zuO2Nx5ExTsrtcVBFj4qUV0KHP8U6x4XHoXOgufGxB1sko_Bx5c5n-w"}', NULL, NULL, NULL, NULL, NULL);


--
-- Data for Name: conversation_participants; Type: TABLE DATA; Schema: public; Owner: -
--

INSERT INTO public.conversation_participants (id, conversation_id, user_id, state, state_changed_at, last_read_message_id, muted, left_at, created_at, updated_at, has_unseen_activity, post_card_push, added_by_id, muted_until, removed_at) VALUES
	(2, 120572821906481, 567254309459191, 'accepted', '2026-12-07 13:43:31.589+00', 184996621160501, false, NULL, '2026-12-07 13:43:31.547563+00', '2026-12-07 13:43:31.606+00', false, true, 613384468505798, NULL, NULL),
	(1, 120572821906481, 613384468505798, 'accepted', '2026-12-07 13:43:31.555+00', 184996621162602, false, NULL, '2026-12-07 13:43:31.547563+00', '2026-12-07 13:43:31.626+00', false, true, NULL, NULL, NULL),
	(3, 803339480614104, 420347805988070, 'accepted', '2026-12-07 13:43:31.645+00', 184996621164803, false, NULL, '2026-12-07 13:43:31.637911+00', '2026-12-07 13:43:31.649+00', false, true, NULL, NULL, NULL),
	(4, 803339480614104, 567254309459191, 'accepted', '2026-12-07 13:43:31.664+00', NULL, false, NULL, '2026-12-07 13:43:31.637911+00', '2026-12-07 13:43:31.664+00', false, true, 420347805988070, NULL, NULL),
	(5, 803339480614104, 612529078498340, 'accepted', '2026-12-07 13:43:31.673+00', 184996621168804, false, NULL, '2026-12-07 13:43:31.637911+00', '2026-12-07 13:43:31.689+00', false, true, 420347805988070, NULL, NULL);


--
-- Data for Name: custom_emojis; Type: TABLE DATA; Schema: public; Owner: -
--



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
	(106393694811157, 760154783278244, 'Referater', NULL, '2026-12-07 13:43:31.846841+00', '2026-12-07 13:43:31.846841+00'),
	(866550190879854, 760154783278244, 'billeder', NULL, '2026-12-07 13:43:31.846841+00', '2026-12-07 13:43:31.846841+00'),
	(298946757625051, 760154783278244, 'Åbent hus', NULL, '2026-12-07 13:43:31.846841+00', '2026-12-07 13:43:31.846841+00'),
	(936401551930400, 286965799437461, 'Vagtplaner', NULL, '2026-12-07 13:43:31.846841+00', '2026-12-07 13:43:31.846841+00'),
	(451705163957326, 286965799437461, 'Kontrakter', NULL, '2026-12-07 13:43:31.846841+00', '2026-12-07 13:43:31.846841+00'),
	(139244455044269, 394905405064438, 'Budget', NULL, '2026-12-07 13:43:31.846841+00', '2026-12-07 13:43:31.846841+00'),
	(214532025193642, 624515960411171, 'Fortroligt', NULL, '2026-12-07 13:43:31.846841+00', '2026-12-07 13:43:31.846841+00');


--
-- Data for Name: documents; Type: TABLE DATA; Schema: public; Owner: -
--

INSERT INTO public.documents (id, group_id, upload_id, uploaded_by_id, title, description, folder, created_at, updated_at, folder_id) VALUES
	(916694164890769, 760154783278244, 595734218073218, NULL, 'replay-referater-1.pdf', NULL, 'Referater', '2026-12-07 13:43:31.846841+00', '2026-12-07 13:43:31.846841+00', 106393694811157),
	(939485607449825, 760154783278244, 284981478507742, NULL, 'replay-referater-2.pdf', NULL, 'Referater', '2026-12-07 13:43:31.846841+00', '2026-12-07 13:43:31.846841+00', 106393694811157),
	(778374326785069, 286965799437461, 828953151685710, NULL, 'replay-vagtplaner-1.pdf', NULL, 'Vagtplaner', '2026-12-07 13:43:31.846841+00', '2026-12-07 13:43:31.846841+00', 936401551930400);


--
-- Data for Name: effective_memberships; Type: TABLE DATA; Schema: public; Owner: -
--

INSERT INTO public.effective_memberships (user_id, group_id, status, direct_role, is_direct, is_inherited, role, effective_role, is_content_visible) VALUES
	(567254309459191, 760154783278244, 'active', 'admin', true, false, 'admin', 'admin', true),
	(613384468505798, 760154783278244, 'active', 'member', true, false, 'member', 'member', true),
	(203295283606547, 760154783278244, 'active', 'member', true, false, 'member', 'member', true),
	(129839559312542, 760154783278244, 'active', 'member', true, false, 'member', 'member', true),
	(612529078498340, 760154783278244, 'active', 'member', true, false, 'member', 'member', true),
	(203295283606547, 162936746574903, 'active', 'admin', true, false, 'admin', 'admin', true),
	(567254309459191, 162936746574903, 'active', 'member', true, false, 'member', 'member', true),
	(420347805988070, 162936746574903, 'active', 'member', true, false, 'member', 'member', true),
	(129839559312542, 345021995418695, 'active', 'admin', true, false, 'admin', 'admin', true),
	(567254309459191, 345021995418695, 'active', 'member', true, false, 'member', 'member', true),
	(613384468505798, 345021995418695, 'active', 'member', true, false, 'member', 'member', true),
	(612529078498340, 345021995418695, 'active', 'member', true, false, 'member', 'member', true),
	(420347805988070, 394905405064438, 'active', 'admin', true, false, 'admin', 'admin', true),
	(567254309459191, 394905405064438, 'active', 'member', true, false, 'member', 'member', true),
	(420347805988070, 286965799437461, 'active', 'admin', true, false, 'admin', 'admin', true),
	(567254309459191, 286965799437461, 'active', 'member', true, false, 'member', 'member', true),
	(612529078498340, 286965799437461, 'active', 'member', true, false, 'member', 'member', true),
	(612529078498340, 889830505899109, 'active', 'admin', true, false, 'admin', 'admin', true),
	(129839559312542, 889830505899109, 'active', 'member', true, false, 'member', 'member', true),
	(567254309459191, 624515960411171, 'active', 'admin', true, true, 'admin', 'admin', true),
	(613384468505798, 624515960411171, 'active', 'member', true, false, 'member', 'member', true);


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
	(288582671271047, 345021995418695, '2026-12-07 13:43:31.253629+00'),
	(511220948182194, 162936746574903, '2026-12-07 13:43:31.427848+00');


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
	(1, 288582671271047, 567254309459191, 'going', '2026-12-07 13:43:31.317377+00', '2026-12-07 13:43:31.317377+00', NULL, NULL, NULL, NULL, NULL),
	(2, 288582671271047, 613384468505798, 'interested', '2026-12-07 13:43:31.358982+00', '2026-12-07 13:43:31.358982+00', NULL, NULL, NULL, NULL, NULL),
	(3, 288582671271047, 612529078498340, 'going', '2026-12-07 13:43:31.388025+00', '2026-12-07 13:43:31.388025+00', NULL, NULL, NULL, NULL, NULL),
	(4, 511220948182194, 567254309459191, 'going', '2026-12-07 13:43:31.473152+00', '2026-12-07 13:43:31.473152+00', NULL, NULL, NULL, NULL, NULL),
	(5, 511220948182194, 420347805988070, 'going', '2026-12-07 13:43:31.514222+00', '2026-12-07 13:43:31.514222+00', NULL, NULL, NULL, NULL, NULL);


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
	(394905405064438, 14, '{}'),
	(286965799437461, 9, '{}'),
	(889830505899109, 8, '{}'),
	(345021995418695, 21, '{}'),
	(162936746574903, 40, '{}'),
	(760154783278244, 60, '{}'),
	(624515960411171, 14, '{}');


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
	(567254309459191, 'b014706bd63ddbb9f17fd1ddd9079c67', '8d116cadedfb674c10183f165157497a2d0d497dbeb33e0125b0f2d3a8f45952', 201, '{"id": 760154783278244, "can": {"join": false, "move": true, "leave": true, "react": true, "invite": true, "comment": true, "moderate": true, "withdraw": false, "administer": true, "createPost": true, "readContent": true, "createSubGroup": true, "uploadDocument": true}, "name": "Haveklubben Østerbro", "slug": "760154783278244", "depth": 1, "point": null, "audience": null, "ancestors": [], "createdAt": "2026-12-07T13:43:30.270Z", "hiddenTabs": [], "description": "Vi dyrker grøntsager, bytter stiklinger og hjælper hinanden med bedene i fælleshaven bag Sankt Kjelds Plads.", "isFavourite": false, "isFollowing": false, "memberCount": 1, "parentGroup": null, "unreadCount": 0, "baseLocation": null, "privacyLevel": "public_group", "sidebarCards": [], "whoCanInvite": "admins", "coverImageUrl": null, "coverThumbUrl": null, "documentCount": 0, "pendingCounts": {"flags": 0, "requests": 0, "spamReports": 0}, "subGroupCount": 0, "coverSquareUrl": null, "moderationMode": "flag_mode", "coverThumbUrl2x": null, "descriptionHtml": "<p>Vi dyrker grøntsager, bytter stiklinger og hjælper hinanden med bedene i fælleshaven bag Sankt Kjelds Plads.</p>", "joinRequirement": null, "welcomeGreeting": "Vi dyrker grøntsager, bytter stiklinger og hjælper hinanden med bedene i fælleshaven bag Sankt Kjelds Plads.", "allowPublicPosts": true, "coverSquareUrl2x": null, "customEmojiCount": 0, "memberCountBasis": "live", "requiresApproval": false, "sharePostsInChat": false, "viewerMembership": {"role": "admin", "status": "active", "isFavourite": false, "showWelcome": false, "suspendedUntil": null, "suspensionReason": null}, "descriptionBlocks": [{"type": "paragraph", "content": [{"text": "Vi dyrker grøntsager, bytter stiklinger og hjælper hinanden med bedene i fælleshaven bag Sankt Kjelds Plads.", "type": "text"}]}], "shareEventsInChat": false, "allowAnonymousPosts": false, "customEmojisEnabled": true, "applicationQuestions": [], "customEmojisWhoCanAdd": "admins_only", "documentsWhoCanUpload": "moderators_only"}', NULL, '2026-12-07 13:43:30.270789+00'),
	(203295283606547, '580872739c1f8991c048ca94a7c60b08', 'ca1158686a73815f36078ab2ed255aa87cf82e817f7f94730da1ef6072efe8ef', 201, '{"id": 162936746574903, "can": {"join": false, "move": true, "leave": true, "react": true, "invite": true, "comment": true, "moderate": true, "withdraw": false, "administer": true, "createPost": true, "readContent": true, "createSubGroup": true, "uploadDocument": true}, "name": "Strikkecafé i Aarhus", "slug": "162936746574903", "depth": 1, "point": null, "audience": null, "ancestors": [], "createdAt": "2026-12-07T13:43:30.320Z", "hiddenTabs": [], "description": "Hver tirsdag på biblioteket. Alle niveauer er velkomne — tag dit eget garn med.", "isFavourite": false, "isFollowing": false, "memberCount": 1, "parentGroup": null, "unreadCount": 0, "baseLocation": null, "privacyLevel": "public_group", "sidebarCards": [], "whoCanInvite": "admins", "coverImageUrl": null, "coverThumbUrl": null, "documentCount": 0, "pendingCounts": {"flags": 0, "requests": 0, "spamReports": 0}, "subGroupCount": 0, "coverSquareUrl": null, "moderationMode": "flag_mode", "coverThumbUrl2x": null, "descriptionHtml": "<p>Hver tirsdag på biblioteket. Alle niveauer er velkomne — tag dit eget garn med.</p>", "joinRequirement": null, "welcomeGreeting": "Hver tirsdag på biblioteket. Alle niveauer er velkomne — tag dit eget garn med.", "allowPublicPosts": true, "coverSquareUrl2x": null, "customEmojiCount": 0, "memberCountBasis": "live", "requiresApproval": false, "sharePostsInChat": false, "viewerMembership": {"role": "admin", "status": "active", "isFavourite": false, "showWelcome": false, "suspendedUntil": null, "suspensionReason": null}, "descriptionBlocks": [{"type": "paragraph", "content": [{"text": "Hver tirsdag på biblioteket. Alle niveauer er velkomne — tag dit eget garn med.", "type": "text"}]}], "shareEventsInChat": false, "allowAnonymousPosts": false, "customEmojisEnabled": true, "applicationQuestions": [], "customEmojisWhoCanAdd": "admins_only", "documentsWhoCanUpload": "moderators_only"}', NULL, '2026-12-07 13:43:30.320598+00'),
	(129839559312542, '73b9612afe3df474d97efa492aaf3adb', '2487db33fa2e723868702ee611adb528da7dc03950eaea08604afa2742e9215b', 201, '{"id": 345021995418695, "can": {"join": false, "move": true, "leave": true, "react": true, "invite": true, "comment": true, "moderate": true, "withdraw": false, "administer": true, "createPost": true, "readContent": true, "createSubGroup": true, "uploadDocument": true}, "name": "Løbeklubben Valby", "slug": "345021995418695", "depth": 1, "point": null, "audience": null, "ancestors": [], "createdAt": "2026-12-07T13:43:30.347Z", "hiddenTabs": [], "description": "Rolige ture i Valbyparken og rundt om Damhussøen. Vi venter på hinanden.", "isFavourite": false, "isFollowing": false, "memberCount": 1, "parentGroup": null, "unreadCount": 0, "baseLocation": null, "privacyLevel": "public_group", "sidebarCards": [], "whoCanInvite": "admins", "coverImageUrl": null, "coverThumbUrl": null, "documentCount": 0, "pendingCounts": {"flags": 0, "requests": 0, "spamReports": 0}, "subGroupCount": 0, "coverSquareUrl": null, "moderationMode": "flag_mode", "coverThumbUrl2x": null, "descriptionHtml": "<p>Rolige ture i Valbyparken og rundt om Damhussøen. Vi venter på hinanden.</p>", "joinRequirement": null, "welcomeGreeting": "Rolige ture i Valbyparken og rundt om Damhussøen. Vi venter på hinanden.", "allowPublicPosts": true, "coverSquareUrl2x": null, "customEmojiCount": 0, "memberCountBasis": "live", "requiresApproval": false, "sharePostsInChat": false, "viewerMembership": {"role": "admin", "status": "active", "isFavourite": false, "showWelcome": false, "suspendedUntil": null, "suspensionReason": null}, "descriptionBlocks": [{"type": "paragraph", "content": [{"text": "Rolige ture i Valbyparken og rundt om Damhussøen. Vi venter på hinanden.", "type": "text"}]}], "shareEventsInChat": false, "allowAnonymousPosts": false, "customEmojisEnabled": true, "applicationQuestions": [], "customEmojisWhoCanAdd": "admins_only", "documentsWhoCanUpload": "moderators_only"}', NULL, '2026-12-07 13:43:30.347272+00'),
	(420347805988070, 'c6f54f7053d8f7624bc32713626a4838', 'a8f54013c7b70fe59d521fc5463fe5d30e6bc4eaf98912fc3e1f51c76b08f81c', 201, '{"id": 394905405064438, "can": {"join": false, "move": true, "leave": true, "react": true, "invite": true, "comment": true, "moderate": true, "withdraw": false, "administer": true, "createPost": true, "readContent": true, "createSubGroup": true, "uploadDocument": true}, "name": "Planlægning af sommerfesten", "slug": "394905405064438", "depth": 1, "point": null, "audience": null, "ancestors": [], "createdAt": "2026-12-07T13:43:30.371Z", "hiddenTabs": [], "description": "Hemmelig gruppe — festen skal være en overraskelse for resten af klubben.", "isFavourite": false, "isFollowing": false, "memberCount": 1, "parentGroup": null, "unreadCount": 0, "baseLocation": null, "privacyLevel": "secret_group", "sidebarCards": [], "whoCanInvite": "admins", "coverImageUrl": null, "coverThumbUrl": null, "documentCount": 0, "pendingCounts": {"flags": 0, "requests": 0, "spamReports": 0}, "subGroupCount": 0, "coverSquareUrl": null, "moderationMode": "flag_mode", "coverThumbUrl2x": null, "descriptionHtml": "<p>Hemmelig gruppe — festen skal være en overraskelse for resten af klubben.</p>", "joinRequirement": null, "welcomeGreeting": "Hemmelig gruppe — festen skal være en overraskelse for resten af klubben.", "allowPublicPosts": true, "coverSquareUrl2x": null, "customEmojiCount": 0, "memberCountBasis": "live", "requiresApproval": true, "sharePostsInChat": false, "viewerMembership": {"role": "admin", "status": "active", "isFavourite": false, "showWelcome": false, "suspendedUntil": null, "suspensionReason": null}, "descriptionBlocks": [{"type": "paragraph", "content": [{"text": "Hemmelig gruppe — festen skal være en overraskelse for resten af klubben.", "type": "text"}]}], "shareEventsInChat": false, "allowAnonymousPosts": false, "customEmojisEnabled": true, "applicationQuestions": [], "customEmojisWhoCanAdd": "admins_only", "documentsWhoCanUpload": "moderators_only"}', NULL, '2026-12-07 13:43:30.371931+00'),
	(420347805988070, '4f19221dc51bf36aae510cb9bb0d66b7', '5b6f1c22bb43f1224a0c71890e10a7c9e9013fe5adab52068a48fd658d8c7948', 201, '{"id": 286965799437461, "can": {"join": false, "move": true, "leave": true, "react": true, "invite": true, "comment": true, "moderate": true, "withdraw": false, "administer": true, "createPost": true, "readContent": true, "createSubGroup": true, "uploadDocument": true}, "name": "Digitale frivillige", "slug": "286965799437461", "depth": 1, "point": null, "audience": null, "ancestors": [], "createdAt": "2026-12-07T13:43:30.392Z", "hiddenTabs": [], "description": "Vi hjælper medlemmerne i gang med Theta. Spørgsmål og erfaringer deles her.", "isFavourite": false, "isFollowing": false, "memberCount": 1, "parentGroup": null, "unreadCount": 0, "baseLocation": null, "privacyLevel": "private_group", "sidebarCards": [], "whoCanInvite": "admins", "coverImageUrl": null, "coverThumbUrl": null, "documentCount": 0, "pendingCounts": {"flags": 0, "requests": 0, "spamReports": 0}, "subGroupCount": 0, "coverSquareUrl": null, "moderationMode": "flag_mode", "coverThumbUrl2x": null, "descriptionHtml": "<p>Vi hjælper medlemmerne i gang med Theta. Spørgsmål og erfaringer deles her.</p>", "joinRequirement": null, "welcomeGreeting": "Vi hjælper medlemmerne i gang med Theta. Spørgsmål og erfaringer deles her.", "allowPublicPosts": true, "coverSquareUrl2x": null, "customEmojiCount": 0, "memberCountBasis": "live", "requiresApproval": true, "sharePostsInChat": false, "viewerMembership": {"role": "admin", "status": "active", "isFavourite": false, "showWelcome": false, "suspendedUntil": null, "suspensionReason": null}, "descriptionBlocks": [{"type": "paragraph", "content": [{"text": "Vi hjælper medlemmerne i gang med Theta. Spørgsmål og erfaringer deles her.", "type": "text"}]}], "shareEventsInChat": false, "allowAnonymousPosts": false, "customEmojisEnabled": true, "applicationQuestions": [], "customEmojisWhoCanAdd": "admins_only", "documentsWhoCanUpload": "moderators_only"}', NULL, '2026-12-07 13:43:30.392057+00'),
	(612529078498340, '9caab11b2f7bfcaefe5eb18a81a8b35e', 'b661388efeea95376494c2d1e3644c085f3cbe3d3d2ddd927dd84c8fbbe1517c', 201, '{"id": 889830505899109, "can": {"join": false, "move": true, "leave": true, "react": true, "invite": true, "comment": true, "moderate": true, "withdraw": false, "administer": true, "createPost": true, "readContent": true, "createSubGroup": true, "uploadDocument": true}, "name": "Fuglekiggere på Amager", "slug": "889830505899109", "depth": 1, "point": null, "audience": null, "ancestors": [], "createdAt": "2026-12-07T13:43:30.413Z", "hiddenTabs": [], "description": "Ture på Vestamager og i Kalvebod Fælled. Kikkert kan lånes.", "isFavourite": false, "isFollowing": false, "memberCount": 1, "parentGroup": null, "unreadCount": 0, "baseLocation": null, "privacyLevel": "public_group", "sidebarCards": [], "whoCanInvite": "admins", "coverImageUrl": null, "coverThumbUrl": null, "documentCount": 0, "pendingCounts": {"flags": 0, "requests": 0, "spamReports": 0}, "subGroupCount": 0, "coverSquareUrl": null, "moderationMode": "flag_mode", "coverThumbUrl2x": null, "descriptionHtml": "<p>Ture på Vestamager og i Kalvebod Fælled. Kikkert kan lånes.</p>", "joinRequirement": null, "welcomeGreeting": "Ture på Vestamager og i Kalvebod Fælled. Kikkert kan lånes.", "allowPublicPosts": true, "coverSquareUrl2x": null, "customEmojiCount": 0, "memberCountBasis": "live", "requiresApproval": false, "sharePostsInChat": false, "viewerMembership": {"role": "admin", "status": "active", "isFavourite": false, "showWelcome": false, "suspendedUntil": null, "suspensionReason": null}, "descriptionBlocks": [{"type": "paragraph", "content": [{"text": "Ture på Vestamager og i Kalvebod Fælled. Kikkert kan lånes.", "type": "text"}]}], "shareEventsInChat": false, "allowAnonymousPosts": false, "customEmojisEnabled": true, "applicationQuestions": [], "customEmojisWhoCanAdd": "admins_only", "documentsWhoCanUpload": "moderators_only"}', NULL, '2026-12-07 13:43:30.413337+00'),
	(567254309459191, '6996ed761701ec75e843eb0366189fb4', '4194b393ba15435d25d50591c6be719872f33119e0fc0e8c85764e20e268de14', 201, '{"id": 624515960411171, "can": {"join": false, "move": true, "leave": true, "react": true, "invite": true, "comment": true, "moderate": true, "withdraw": false, "administer": true, "createPost": true, "readContent": true, "createSubGroup": true, "uploadDocument": true}, "name": "Bestyrelsen", "slug": "624515960411171", "depth": 2, "point": null, "audience": "members_only", "ancestors": [{"id": 760154783278244, "name": "Haveklubben Østerbro", "slug": "760154783278244", "depth": 1}], "createdAt": "2026-12-07T13:43:30.434Z", "hiddenTabs": [], "description": "Bestyrelsens arbejdsrum: referater, budget og beslutninger.", "isFavourite": false, "isFollowing": false, "memberCount": 1, "parentGroup": {"id": 760154783278244, "name": "Haveklubben Østerbro", "slug": "760154783278244"}, "unreadCount": 0, "baseLocation": null, "privacyLevel": "private_group", "sidebarCards": [], "whoCanInvite": "admins", "coverImageUrl": null, "coverThumbUrl": null, "documentCount": 0, "pendingCounts": {"flags": 0, "requests": 0, "spamReports": 0}, "subGroupCount": 0, "coverSquareUrl": null, "moderationMode": "flag_mode", "coverThumbUrl2x": null, "descriptionHtml": "<p>Bestyrelsens arbejdsrum: referater, budget og beslutninger.</p>", "joinRequirement": null, "welcomeGreeting": "Bestyrelsens arbejdsrum: referater, budget og beslutninger.", "allowPublicPosts": true, "coverSquareUrl2x": null, "customEmojiCount": 0, "memberCountBasis": "live", "requiresApproval": true, "sharePostsInChat": false, "viewerMembership": {"role": "admin", "status": "active", "isFavourite": false, "showWelcome": false, "suspendedUntil": null, "suspensionReason": null}, "descriptionBlocks": [{"type": "paragraph", "content": [{"text": "Bestyrelsens arbejdsrum: referater, budget og beslutninger.", "type": "text"}]}], "shareEventsInChat": false, "allowAnonymousPosts": false, "customEmojisEnabled": true, "applicationQuestions": [], "customEmojisWhoCanAdd": "admins_only", "documentsWhoCanUpload": "moderators_only"}', NULL, '2026-12-07 13:43:30.434853+00'),
	(567254309459191, 'a5082ba622048526fcb5b83003dc8080', '04b4b9a54ea0f11c61c79a93894fbad75bad74278fd0d391502941712bdc6b93', 201, '{"id": 759131633771557, "can": {"pin": true, "edit": true, "flag": false, "hide": true, "react": true, "unpin": false, "delete": true, "unhide": false, "comment": true, "makePublic": false, "makePrivate": false, "shareInChat": false, "reportIllegal": false, "addToDocuments": true, "removalNotifiesAuthor": false}, "group": {"id": 760154783278244, "name": "Haveklubben Østerbro", "slug": "760154783278244"}, "polls": [{"id": 327397305586786, "can": {"vote": true}, "max": null, "min": null, "name": "Hvilken dag passer dig?", "type": "regular", "status": "open", "closeAt": null, "myVotes": [], "options": [{"html": "Lørdag d. 12.", "digest": "4c8ae05c5efabe4264f54a4087475bfb50be4dc9", "voters": [], "voteCount": 0}, {"html": "Søndag d. 13.", "digest": "5b77af0ca7b4794564348aec51ddd53df6987e6d", "voters": [], "voteCount": 0}, {"html": "Lørdag d. 19.", "digest": "aba77cedf6acd33002980e333c5ee590da517fca", "voters": [], "voteCount": 0}], "results": "always", "chartType": "bar", "voterCount": 0, "votersVisible": false}], "title": "Arbejdsdag i haven", "author": {"id": 567254309459191, "name": "Mette Jensen", "isBot": false, "avatar": {"large": "/api/v1/media/letter-avatars/M/4/256.png", "small": "/api/v1/media/letter-avatars/M/4/48.png", "medium": "/api/v1/media/letter-avatars/M/4/96.png"}}, "viaApp": null, "appCard": null, "excerpt": "Hej alle sammen! Foråret er på vej, og bedene trænger til en kærlig hånd. Vi mødes ved redskabsskuret og tager det i tre hold: Lugning af krydderurtebedet Beskæring af æbletræerne Oprydning i kompostbunkerne Der er kaffe og kage bagefter. Stem på datoen herunder.", "bodyHtml": "<p>Hej alle sammen! Foråret er på vej, og bedene trænger til en kærlig hånd.</p>\n<p>Vi mødes ved redskabsskuret og tager det i tre hold:</p>\n<ul>\n<li>Lugning af krydderurtebedet</li>\n<li>Beskæring af æbletræerne</li>\n<li>Oprydning i kompostbunkerne</li>\n</ul>\n<p>Der er kaffe og kage bagefter. Stem på datoen herunder.</p>", "bumpedAt": "2026-12-07T13:43:30.454Z", "comments": [], "editedAt": null, "isHidden": false, "isPinned": false, "isPublic": false, "broadcast": null, "createdAt": "2026-12-07T13:43:30.454Z", "permalink": "/grupper/760154783278244/opslag/759131633771557", "reactions": {"mine": null, "counts": []}, "bodyBlocks": [{"type": "paragraph", "content": [{"text": "Hej alle sammen! Foråret er på vej, og bedene trænger til en kærlig hånd.", "type": "text"}]}, {"type": "paragraph", "content": [{"text": "Vi mødes ved redskabsskuret og tager det i tre hold:", "type": "text"}]}, {"type": "list", "items": [[{"type": "paragraph", "content": [{"text": "Lugning af krydderurtebedet", "type": "text"}]}], [{"type": "paragraph", "content": [{"text": "Beskæring af æbletræerne", "type": "text"}]}], [{"type": "paragraph", "content": [{"text": "Oprydning i kompostbunkerne", "type": "text"}]}]], "ordered": false}, {"type": "paragraph", "content": [{"text": "Der er kaffe og kage bagefter. Stem på datoen herunder.", "type": "text"}]}], "bodyFormat": 1, "replyCount": 0, "attachments": [], "authorBadge": null, "isAnonymous": false, "publishedAt": "2026-12-07T13:43:30.454Z", "isBookmarked": false, "viewerLastSeenAt": null, "authorAffiliation": null, "anonymousAuthorRef": null, "notificationsMuted": false, "unreadCommentCount": 0, "topLevelCommentCount": 0, "dismissedLinkPreviewUrl": null}', NULL, '2026-12-07 13:43:30.454074+00'),
	(613384468505798, '6bfbb71560b0b9beb60812b0d48116be', '5b024c31289dbca560ab1950bada20114238cfad1493bc84f2efb5c76373ce09', 201, '{"id": 871049438704852, "can": {"edit": true, "flag": false, "hide": false, "react": true, "reply": true, "delete": true, "unhide": false, "reportIllegal": false, "addToDocuments": false, "removalNotifiesAuthor": false}, "depth": 0, "state": "comment", "author": {"id": 613384468505798, "name": "Jens Nielsen", "isBot": false, "avatar": {"large": "/api/v1/media/letter-avatars/J/10/256.png", "small": "/api/v1/media/letter-avatars/J/10/48.png", "medium": "/api/v1/media/letter-avatars/J/10/96.png"}}, "viaApp": null, "bodyHtml": "<p>Jeg tager gerne æbletræerne. Har nogen en ordentlig grensaks?</p>", "editedAt": null, "isHidden": false, "parentId": null, "createdAt": "2026-12-07T13:43:30.645Z", "reactions": {"mine": null, "counts": []}, "bodyBlocks": [{"type": "paragraph", "content": [{"text": "Jeg tager gerne æbletræerne. Har nogen en ordentlig grensaks?", "type": "text"}]}], "bodyFormat": 1, "replyCount": 0, "attachments": [], "authorBadge": null, "isAnonymous": false, "publishedAt": "2026-12-07T13:43:30.645Z", "authorAffiliation": null, "anonymousAuthorRef": null, "byAnonymousPostAuthor": false, "dismissedLinkPreviewUrl": null}', NULL, '2026-12-07 13:43:30.64541+00'),
	(129839559312542, 'a670675582288365048cc836257bbc7c', '1d4cfdc6b530f76bc3e64a4b133838bb29cafa7bac4801b382ebb8ca8125c852', 201, '{"id": 772955258295322, "can": {"edit": true, "flag": false, "hide": false, "react": true, "reply": true, "delete": true, "unhide": false, "reportIllegal": false, "addToDocuments": false, "removalNotifiesAuthor": false}, "depth": 0, "state": "comment", "author": {"id": 129839559312542, "name": "Ole Pedersen", "isBot": false, "avatar": {"large": "/api/v1/media/letter-avatars/O/0/256.png", "small": "/api/v1/media/letter-avatars/O/0/48.png", "medium": "/api/v1/media/letter-avatars/O/0/96.png"}}, "viaApp": null, "bodyHtml": "<p>Jeg har en, du kan låne. Den ligger i skuret.</p>", "editedAt": null, "isHidden": false, "parentId": null, "createdAt": "2026-12-07T13:43:30.704Z", "reactions": {"mine": null, "counts": []}, "bodyBlocks": [{"type": "paragraph", "content": [{"text": "Jeg har en, du kan låne. Den ligger i skuret.", "type": "text"}]}], "bodyFormat": 1, "replyCount": 0, "attachments": [], "authorBadge": null, "isAnonymous": false, "publishedAt": "2026-12-07T13:43:30.704Z", "authorAffiliation": null, "anonymousAuthorRef": null, "byAnonymousPostAuthor": false, "dismissedLinkPreviewUrl": null}', NULL, '2026-12-07 13:43:30.704599+00'),
	(203295283606547, '1782fd2c9f2bf7989b85e1b6a5cb8441', '71bead45cb295f2f0045b002e0feb6e943661e599de140aee2ee7cdafbaf7367', 201, '{"id": 683266529911964, "can": {"edit": true, "flag": false, "hide": false, "react": true, "reply": true, "delete": true, "unhide": false, "reportIllegal": false, "addToDocuments": false, "removalNotifiesAuthor": false}, "depth": 0, "state": "comment", "author": {"id": 203295283606547, "name": "Anne Larsen", "isBot": false, "avatar": {"large": "/api/v1/media/letter-avatars/A/5/256.png", "small": "/api/v1/media/letter-avatars/A/5/48.png", "medium": "/api/v1/media/letter-avatars/A/5/96.png"}}, "viaApp": null, "bodyHtml": "<p>Jeg kan desværre kun om søndagen, men så kommer jeg med kage 🍰</p>", "editedAt": null, "isHidden": false, "parentId": null, "createdAt": "2026-12-07T13:43:30.740Z", "reactions": {"mine": null, "counts": []}, "bodyBlocks": [{"type": "paragraph", "content": [{"text": "Jeg kan desværre kun om søndagen, men så kommer jeg med kage 🍰", "type": "text"}]}], "bodyFormat": 1, "replyCount": 0, "attachments": [], "authorBadge": null, "isAnonymous": false, "publishedAt": "2026-12-07T13:43:30.740Z", "authorAffiliation": null, "anonymousAuthorRef": null, "byAnonymousPostAuthor": false, "dismissedLinkPreviewUrl": null}', NULL, '2026-12-07 13:43:30.740204+00'),
	(612529078498340, '886bebe2a773ac33c5159d5302cc463b', '7df8fd396b9123813e2cb03c61a8fac0a2331a6b508df9a4b722adcc6dd2aad0', 201, '{"id": 771281458926617, "can": {"pin": false, "edit": true, "flag": false, "hide": false, "react": true, "unpin": false, "delete": true, "unhide": false, "comment": true, "makePublic": false, "makePrivate": false, "shareInChat": false, "reportIllegal": false, "addToDocuments": false, "removalNotifiesAuthor": false}, "group": {"id": 760154783278244, "name": "Haveklubben Østerbro", "slug": "760154783278244"}, "polls": [], "title": null, "author": {"id": 612529078498340, "name": "Søren Madsen", "isBot": false, "avatar": {"large": "/api/v1/media/letter-avatars/S/10/256.png", "small": "/api/v1/media/letter-avatars/S/10/48.png", "medium": "/api/v1/media/letter-avatars/S/10/96.png"}}, "viaApp": null, "appCard": null, "excerpt": "Nogen der vil bytte squashplanter for tomatplanter? Jeg har sået alt for mange 😅", "bodyHtml": "<p>Nogen der vil bytte squashplanter for tomatplanter? Jeg har sået alt for mange 😅</p>", "bumpedAt": "2026-12-07T13:43:30.776Z", "comments": [], "editedAt": null, "isHidden": false, "isPinned": false, "isPublic": false, "broadcast": null, "createdAt": "2026-12-07T13:43:30.776Z", "permalink": "/grupper/760154783278244/opslag/771281458926617", "reactions": {"mine": null, "counts": []}, "bodyBlocks": [{"type": "paragraph", "content": [{"text": "Nogen der vil bytte squashplanter for tomatplanter? Jeg har sået alt for mange 😅", "type": "text"}]}], "bodyFormat": 1, "replyCount": 0, "attachments": [], "authorBadge": null, "isAnonymous": false, "publishedAt": "2026-12-07T13:43:30.776Z", "isBookmarked": false, "viewerLastSeenAt": null, "authorAffiliation": null, "anonymousAuthorRef": null, "notificationsMuted": false, "unreadCommentCount": 0, "topLevelCommentCount": 0, "dismissedLinkPreviewUrl": null}', NULL, '2026-12-07 13:43:30.776584+00'),
	(567254309459191, 'e5676cc1a5931cb7884a46910a5b4445', 'f8ba58d23e3eae7253fe488605f97c58176421f38e50edf7460141ab2135acd7', 201, '{"id": 210459203851492, "can": {"edit": true, "flag": false, "hide": true, "react": true, "reply": true, "delete": true, "unhide": false, "reportIllegal": false, "addToDocuments": true, "removalNotifiesAuthor": false}, "depth": 0, "state": "comment", "author": {"id": 567254309459191, "name": "Mette Jensen", "isBot": false, "avatar": {"large": "/api/v1/media/letter-avatars/M/4/256.png", "small": "/api/v1/media/letter-avatars/M/4/48.png", "medium": "/api/v1/media/letter-avatars/M/4/96.png"}}, "viaApp": null, "bodyHtml": "<p>Ja tak! Jeg har tre ekstra tomater af sorten Gardener’s Delight.</p>", "editedAt": null, "isHidden": false, "parentId": null, "createdAt": "2026-12-07T13:43:30.823Z", "reactions": {"mine": null, "counts": []}, "bodyBlocks": [{"type": "paragraph", "content": [{"text": "Ja tak! Jeg har tre ekstra tomater af sorten Gardener’s Delight.", "type": "text"}]}], "bodyFormat": 1, "replyCount": 0, "attachments": [], "authorBadge": null, "isAnonymous": false, "publishedAt": "2026-12-07T13:43:30.823Z", "authorAffiliation": null, "anonymousAuthorRef": null, "byAnonymousPostAuthor": false, "dismissedLinkPreviewUrl": null}', NULL, '2026-12-07 13:43:30.823254+00'),
	(129839559312542, 'f557e21e72be6756899d5830cfa47063', '6ba98fe245198511e955916ebd8c1cee9457ee20e3bf5b325a243468cc2bfce2', 201, '{"id": 191121151915137, "can": {"pin": false, "edit": true, "flag": false, "hide": false, "react": true, "unpin": false, "delete": true, "unhide": false, "comment": true, "makePublic": false, "makePrivate": false, "shareInChat": false, "reportIllegal": false, "addToDocuments": false, "removalNotifiesAuthor": false}, "group": {"id": 760154783278244, "name": "Haveklubben Østerbro", "slug": "760154783278244"}, "polls": [], "title": "Fællesspisningsarrangementet i juni", "author": {"id": 129839559312542, "name": "Ole Pedersen", "isBot": false, "avatar": {"large": "/api/v1/media/letter-avatars/O/0/256.png", "small": "/api/v1/media/letter-avatars/O/0/48.png", "medium": "/api/v1/media/letter-avatars/O/0/96.png"}}, "viaApp": null, "appCard": null, "excerpt": "Vi gentager succesen fra sidste år med fællesspisning i haven. Alle tager en ret med, og vi sørger for borde, bænke og lys. Skriv hvis du vil hjælpe med opstilling — @Mette Jensen har allerede sagt ja til at stå for musikken.", "bodyHtml": "<p>Vi gentager succesen fra sidste år med fællesspisning i haven. Alle tager en ret med, og vi sørger for borde, bænke og lys. Skriv hvis du vil hjælpe med opstilling — <a href=\"/profil/567254309459191\" class=\"mention\" data-user-id=\"567254309459191\">@Mette Jensen</a> har allerede sagt ja til at stå for musikken.</p>", "bumpedAt": "2026-12-07T13:43:30.855Z", "comments": [], "editedAt": null, "isHidden": false, "isPinned": false, "isPublic": false, "broadcast": null, "createdAt": "2026-12-07T13:43:30.855Z", "permalink": "/grupper/760154783278244/opslag/191121151915137", "reactions": {"mine": null, "counts": []}, "bodyBlocks": [{"type": "paragraph", "content": [{"text": "Vi gentager succesen fra sidste år med fællesspisning i haven. Alle tager en ret med, og vi sørger for borde, bænke og lys. Skriv hvis du vil hjælpe med opstilling — ", "type": "text"}, {"name": "Mette Jensen", "type": "mention", "userId": 567254309459191}, {"text": " har allerede sagt ja til at stå for musikken.", "type": "text"}]}], "bodyFormat": 1, "replyCount": 0, "attachments": [], "authorBadge": null, "isAnonymous": false, "publishedAt": "2026-12-07T13:43:30.855Z", "isBookmarked": false, "viewerLastSeenAt": null, "authorAffiliation": null, "anonymousAuthorRef": null, "notificationsMuted": false, "unreadCommentCount": 0, "topLevelCommentCount": 0, "dismissedLinkPreviewUrl": null}', NULL, '2026-12-07 13:43:30.855915+00'),
	(567254309459191, '757112c6480a5a72d71fead370721ab9', 'c562a43ae81430a7fa745f0e0c49d670f43e4eb93f58f2c6611c23730ec29fc0', 201, '{"id": 962338075129042, "can": {"pin": true, "edit": true, "flag": false, "hide": true, "react": true, "unpin": false, "delete": true, "unhide": false, "comment": true, "makePublic": false, "makePrivate": false, "shareInChat": false, "reportIllegal": false, "addToDocuments": true, "removalNotifiesAuthor": false}, "group": {"id": 624515960411171, "name": "Bestyrelsen", "slug": "624515960411171"}, "polls": [], "title": "Referat fra bestyrelsesmødet", "author": {"id": 567254309459191, "name": "Mette Jensen", "isBot": false, "avatar": {"large": "/api/v1/media/letter-avatars/M/4/256.png", "small": "/api/v1/media/letter-avatars/M/4/48.png", "medium": "/api/v1/media/letter-avatars/M/4/96.png"}}, "viaApp": null, "appCard": null, "excerpt": "Kort referat: Budgettet for næste år er godkendt. Vi søger kommunen om et nyt redskabsskur. Næste møde er den første mandag i måneden. Sig til, hvis I har rettelser.", "bodyHtml": "<p>Kort referat:</p>\n<ol>\n<li>Budgettet for næste år er godkendt.</li>\n<li>Vi søger kommunen om et nyt redskabsskur.</li>\n<li>Næste møde er den første mandag i måneden.</li>\n</ol>\n<p>Sig til, hvis I har rettelser.</p>", "bumpedAt": "2026-12-07T13:43:30.917Z", "comments": [], "editedAt": null, "isHidden": false, "isPinned": false, "isPublic": false, "broadcast": null, "createdAt": "2026-12-07T13:43:30.917Z", "permalink": "/grupper/624515960411171/opslag/962338075129042", "reactions": {"mine": null, "counts": []}, "bodyBlocks": [{"type": "paragraph", "content": [{"text": "Kort referat:", "type": "text"}]}, {"type": "list", "items": [[{"type": "paragraph", "content": [{"text": "Budgettet for næste år er godkendt.", "type": "text"}]}], [{"type": "paragraph", "content": [{"text": "Vi søger kommunen om et nyt redskabsskur.", "type": "text"}]}], [{"type": "paragraph", "content": [{"text": "Næste møde er den første mandag i måneden.", "type": "text"}]}]], "ordered": true}, {"type": "paragraph", "content": [{"text": "Sig til, hvis I har rettelser.", "type": "text"}]}], "bodyFormat": 1, "replyCount": 0, "attachments": [], "authorBadge": null, "isAnonymous": false, "publishedAt": "2026-12-07T13:43:30.917Z", "isBookmarked": false, "viewerLastSeenAt": null, "authorAffiliation": {"id": 760154783278244, "name": "Haveklubben Østerbro", "slug": "760154783278244"}, "anonymousAuthorRef": null, "notificationsMuted": false, "unreadCommentCount": 0, "topLevelCommentCount": 0, "dismissedLinkPreviewUrl": null}', NULL, '2026-12-07 13:43:30.917765+00'),
	(613384468505798, '214bc5a06fccd29589d29edf8117f3ea', 'f5bd3cf6ea1ae1e6c63f1c4c5768323253da2eff5693c880b18de468cf151a7b', 201, '{"id": 696667530941492, "can": {"edit": true, "flag": false, "hide": false, "react": true, "reply": true, "delete": true, "unhide": false, "reportIllegal": false, "addToDocuments": false, "removalNotifiesAuthor": false}, "depth": 0, "state": "comment", "author": {"id": 613384468505798, "name": "Jens Nielsen", "isBot": false, "avatar": {"large": "/api/v1/media/letter-avatars/J/10/256.png", "small": "/api/v1/media/letter-avatars/J/10/48.png", "medium": "/api/v1/media/letter-avatars/J/10/96.png"}}, "viaApp": null, "bodyHtml": "<p>Tak for referatet. Ingen rettelser herfra.</p>", "editedAt": null, "isHidden": false, "parentId": null, "createdAt": "2026-12-07T13:43:30.936Z", "reactions": {"mine": null, "counts": []}, "bodyBlocks": [{"type": "paragraph", "content": [{"text": "Tak for referatet. Ingen rettelser herfra.", "type": "text"}]}], "bodyFormat": 1, "replyCount": 0, "attachments": [], "authorBadge": null, "isAnonymous": false, "publishedAt": "2026-12-07T13:43:30.936Z", "authorAffiliation": null, "anonymousAuthorRef": null, "byAnonymousPostAuthor": false, "dismissedLinkPreviewUrl": null}', NULL, '2026-12-07 13:43:30.936735+00'),
	(203295283606547, '3524186a10fb73d4cd7b05b09965ac40', '9ce8e111c9f20185c4b9b9f25102c5e5cb79e32a3d815506f8e6c355a176a690', 201, '{"id": 880488645940320, "can": {"pin": true, "edit": true, "flag": false, "hide": true, "react": true, "unpin": false, "delete": true, "unhide": false, "comment": true, "makePublic": false, "makePrivate": false, "shareInChat": false, "reportIllegal": false, "addToDocuments": true, "removalNotifiesAuthor": false}, "group": {"id": 162936746574903, "name": "Strikkecafé i Aarhus", "slug": "162936746574903"}, "polls": [], "title": null, "author": {"id": 203295283606547, "name": "Anne Larsen", "isBot": false, "avatar": {"large": "/api/v1/media/letter-avatars/A/5/256.png", "small": "/api/v1/media/letter-avatars/A/5/48.png", "medium": "/api/v1/media/letter-avatars/A/5/96.png"}}, "viaApp": null, "appCard": null, "excerpt": "Se lige den hue, Karin strikkede færdig i går! Mønsteret hedder “Bølgen” og er gratis — jeg tager en udskrift med på tirsdag.", "bodyHtml": "<p>Se lige den hue, Karin strikkede færdig i går! Mønsteret hedder “Bølgen” og er gratis — jeg tager en udskrift med på tirsdag.</p>", "bumpedAt": "2026-12-07T13:43:30.970Z", "comments": [], "editedAt": null, "isHidden": false, "isPinned": false, "isPublic": false, "broadcast": null, "createdAt": "2026-12-07T13:43:30.970Z", "permalink": "/grupper/162936746574903/opslag/880488645940320", "reactions": {"mine": null, "counts": []}, "bodyBlocks": [{"type": "paragraph", "content": [{"text": "Se lige den hue, Karin strikkede færdig i går! Mønsteret hedder “Bølgen” og er gratis — jeg tager en udskrift med på tirsdag.", "type": "text"}]}], "bodyFormat": 1, "replyCount": 0, "attachments": [], "authorBadge": null, "isAnonymous": false, "publishedAt": "2026-12-07T13:43:30.970Z", "isBookmarked": false, "viewerLastSeenAt": null, "authorAffiliation": null, "anonymousAuthorRef": null, "notificationsMuted": false, "unreadCommentCount": 0, "topLevelCommentCount": 0, "dismissedLinkPreviewUrl": null}', NULL, '2026-12-07 13:43:30.970131+00'),
	(420347805988070, '5e7c6bc0e095dd30b83525e00fe8fa4d', '63c11c75a0090388ded8c26235e29d3627818a0ea6854f53e529b742acdea913', 201, '{"id": 181197512914104, "can": {"edit": true, "flag": false, "hide": false, "react": true, "reply": true, "delete": true, "unhide": false, "reportIllegal": false, "addToDocuments": false, "removalNotifiesAuthor": false}, "depth": 0, "state": "comment", "author": {"id": 420347805988070, "name": "Karin Holm", "isBot": false, "avatar": {"large": "/api/v1/media/letter-avatars/K/5/256.png", "small": "/api/v1/media/letter-avatars/K/5/48.png", "medium": "/api/v1/media/letter-avatars/K/5/96.png"}}, "viaApp": null, "bodyHtml": "<p>Tak! Den tog kun tre aftener 🧶</p>", "editedAt": null, "isHidden": false, "parentId": null, "createdAt": "2026-12-07T13:43:31.013Z", "reactions": {"mine": null, "counts": []}, "bodyBlocks": [{"type": "paragraph", "content": [{"text": "Tak! Den tog kun tre aftener 🧶", "type": "text"}]}], "bodyFormat": 1, "replyCount": 0, "attachments": [], "authorBadge": null, "isAnonymous": false, "publishedAt": "2026-12-07T13:43:31.013Z", "authorAffiliation": null, "anonymousAuthorRef": null, "byAnonymousPostAuthor": false, "dismissedLinkPreviewUrl": null}', NULL, '2026-12-07 13:43:31.013793+00'),
	(567254309459191, '1c9ae444566bc3472a07e643deb0a5b7', '4dcf87c861562728471033278a61085d60e23bf4f425fca12529b639d86f2476', 201, '{"id": 312390387307610, "can": {"edit": true, "flag": false, "hide": false, "react": true, "reply": true, "delete": true, "unhide": false, "reportIllegal": false, "addToDocuments": false, "removalNotifiesAuthor": false}, "depth": 0, "state": "comment", "author": {"id": 567254309459191, "name": "Mette Jensen", "isBot": false, "avatar": {"large": "/api/v1/media/letter-avatars/M/4/256.png", "small": "/api/v1/media/letter-avatars/M/4/48.png", "medium": "/api/v1/media/letter-avatars/M/4/96.png"}}, "viaApp": null, "bodyHtml": "<p>Den er så fin. Jeg vil gerne have en kopi af mønsteret.</p>", "editedAt": null, "isHidden": false, "parentId": null, "createdAt": "2026-12-07T13:43:31.037Z", "reactions": {"mine": null, "counts": []}, "bodyBlocks": [{"type": "paragraph", "content": [{"text": "Den er så fin. Jeg vil gerne have en kopi af mønsteret.", "type": "text"}]}], "bodyFormat": 1, "replyCount": 0, "attachments": [], "authorBadge": null, "isAnonymous": false, "publishedAt": "2026-12-07T13:43:31.037Z", "authorAffiliation": null, "anonymousAuthorRef": null, "byAnonymousPostAuthor": false, "dismissedLinkPreviewUrl": null}', NULL, '2026-12-07 13:43:31.03743+00'),
	(567254309459191, '27c3f0aa7889c00e8b2fd6ebe710bd19', '0d99f21879dd478b838675e218934d284a753273ab144c20d60c68c8abb18018', 201, '{"id": 278069302875200, "can": {"pin": false, "edit": true, "flag": false, "hide": false, "react": true, "unpin": false, "delete": true, "unhide": false, "comment": true, "makePublic": false, "makePrivate": false, "shareInChat": false, "reportIllegal": false, "addToDocuments": false, "removalNotifiesAuthor": false}, "group": {"id": 162936746574903, "name": "Strikkecafé i Aarhus", "slug": "162936746574903"}, "polls": [], "title": null, "author": {"id": 567254309459191, "name": "Mette Jensen", "isBot": false, "avatar": {"large": "/api/v1/media/letter-avatars/M/4/256.png", "small": "/api/v1/media/letter-avatars/M/4/48.png", "medium": "/api/v1/media/letter-avatars/M/4/96.png"}}, "viaApp": null, "appCard": null, "excerpt": "Er der nogen, der kan hjælpe mig med at samle masker op langs kanten? Jeg får altid huller.", "bodyHtml": "<p>Er der nogen, der kan hjælpe mig med at samle masker op langs kanten? Jeg får altid huller.</p>", "bumpedAt": "2026-12-07T13:43:31.059Z", "comments": [], "editedAt": null, "isHidden": false, "isPinned": false, "isPublic": false, "broadcast": null, "createdAt": "2026-12-07T13:43:31.059Z", "permalink": "/grupper/162936746574903/opslag/278069302875200", "reactions": {"mine": null, "counts": []}, "bodyBlocks": [{"type": "paragraph", "content": [{"text": "Er der nogen, der kan hjælpe mig med at samle masker op langs kanten? Jeg får altid huller.", "type": "text"}]}], "bodyFormat": 1, "replyCount": 0, "attachments": [], "authorBadge": null, "isAnonymous": false, "publishedAt": "2026-12-07T13:43:31.059Z", "isBookmarked": false, "viewerLastSeenAt": null, "authorAffiliation": null, "anonymousAuthorRef": null, "notificationsMuted": false, "unreadCommentCount": 0, "topLevelCommentCount": 0, "dismissedLinkPreviewUrl": null}', NULL, '2026-12-07 13:43:31.059742+00'),
	(203295283606547, '4b4d7526d11a02d64a76e88eade0782b', '512889d4a6753798e947ef553462b397e7813231d58750d102afe5aede4d5896', 201, '{"id": 483170892518463, "can": {"edit": true, "flag": false, "hide": true, "react": true, "reply": true, "delete": true, "unhide": false, "reportIllegal": false, "addToDocuments": true, "removalNotifiesAuthor": false}, "depth": 0, "state": "comment", "author": {"id": 203295283606547, "name": "Anne Larsen", "isBot": false, "avatar": {"large": "/api/v1/media/letter-avatars/A/5/256.png", "small": "/api/v1/media/letter-avatars/A/5/48.png", "medium": "/api/v1/media/letter-avatars/A/5/96.png"}}, "viaApp": null, "bodyHtml": "<p>Det viser jeg dig gerne på tirsdag. Tricket er at tage maskerne et halvt led inde.</p>", "editedAt": null, "isHidden": false, "parentId": null, "createdAt": "2026-12-07T13:43:31.078Z", "reactions": {"mine": null, "counts": []}, "bodyBlocks": [{"type": "paragraph", "content": [{"text": "Det viser jeg dig gerne på tirsdag. Tricket er at tage maskerne et halvt led inde.", "type": "text"}]}], "bodyFormat": 1, "replyCount": 0, "attachments": [], "authorBadge": null, "isAnonymous": false, "publishedAt": "2026-12-07T13:43:31.078Z", "authorAffiliation": null, "anonymousAuthorRef": null, "byAnonymousPostAuthor": false, "dismissedLinkPreviewUrl": null}', NULL, '2026-12-07 13:43:31.078203+00'),
	(129839559312542, 'fa32a2c59297461c5026cfc057cf752a', '858953270ad36feb904ae9d9143e7ef1bd16aa0cd74465c72d4cc717f92f7914', 201, '{"id": 134588541215961, "can": {"pin": true, "edit": true, "flag": false, "hide": true, "react": true, "unpin": false, "delete": true, "unhide": false, "comment": true, "makePublic": false, "makePrivate": false, "shareInChat": false, "reportIllegal": false, "addToDocuments": true, "removalNotifiesAuthor": false}, "group": {"id": 345021995418695, "name": "Løbeklubben Valby", "slug": "345021995418695"}, "polls": [], "title": null, "author": {"id": 129839559312542, "name": "Ole Pedersen", "isBot": false, "avatar": {"large": "/api/v1/media/letter-avatars/O/0/256.png", "small": "/api/v1/media/letter-avatars/O/0/48.png", "medium": "/api/v1/media/letter-avatars/O/0/96.png"}}, "viaApp": null, "appCard": null, "excerpt": "Godt løbet i morges, alle sammen! 7 km i regnvejr — I er seje. 💪", "bodyHtml": "<p>Godt løbet i morges, alle sammen! 7 km i regnvejr — I er seje. 💪</p>", "bumpedAt": "2026-12-07T13:43:31.097Z", "comments": [], "editedAt": null, "isHidden": false, "isPinned": false, "isPublic": false, "broadcast": null, "createdAt": "2026-12-07T13:43:31.097Z", "permalink": "/grupper/345021995418695/opslag/134588541215961", "reactions": {"mine": null, "counts": []}, "bodyBlocks": [{"type": "paragraph", "content": [{"text": "Godt løbet i morges, alle sammen! 7 km i regnvejr — I er seje. 💪", "type": "text"}]}], "bodyFormat": 1, "replyCount": 0, "attachments": [], "authorBadge": null, "isAnonymous": false, "publishedAt": "2026-12-07T13:43:31.097Z", "isBookmarked": false, "viewerLastSeenAt": null, "authorAffiliation": null, "anonymousAuthorRef": null, "notificationsMuted": false, "unreadCommentCount": 0, "topLevelCommentCount": 0, "dismissedLinkPreviewUrl": null}', NULL, '2026-12-07 13:43:31.097774+00'),
	(613384468505798, 'f79f02ad0de6b4613cbecba075317922', '3fbdc1565e06ac49af9e94c6dd1e204f6010d3373a789f2936549c8471386909', 201, '{"id": 933343712154698, "can": {"edit": true, "flag": false, "hide": false, "react": true, "reply": true, "delete": true, "unhide": false, "reportIllegal": false, "addToDocuments": false, "removalNotifiesAuthor": false}, "depth": 0, "state": "comment", "author": {"id": 613384468505798, "name": "Jens Nielsen", "isBot": false, "avatar": {"large": "/api/v1/media/letter-avatars/J/10/256.png", "small": "/api/v1/media/letter-avatars/J/10/48.png", "medium": "/api/v1/media/letter-avatars/J/10/96.png"}}, "viaApp": null, "bodyHtml": "<p>Mine sko er stadig ikke tørre 😄</p>", "editedAt": null, "isHidden": false, "parentId": null, "createdAt": "2026-12-07T13:43:31.141Z", "reactions": {"mine": null, "counts": []}, "bodyBlocks": [{"type": "paragraph", "content": [{"text": "Mine sko er stadig ikke tørre 😄", "type": "text"}]}], "bodyFormat": 1, "replyCount": 0, "attachments": [], "authorBadge": null, "isAnonymous": false, "publishedAt": "2026-12-07T13:43:31.141Z", "authorAffiliation": null, "anonymousAuthorRef": null, "byAnonymousPostAuthor": false, "dismissedLinkPreviewUrl": null}', NULL, '2026-12-07 13:43:31.14137+00'),
	(420347805988070, 'c70eabe2e648dd81dc50b92d6597e723', 'b09fc869f334662c479feb195a9c9ab86c951a2b3b6096f228115fad1f432cf1', 201, '{"id": 247743608054827, "can": {"pin": true, "edit": true, "flag": false, "hide": true, "react": true, "unpin": false, "delete": true, "unhide": false, "comment": true, "makePublic": true, "makePrivate": false, "shareInChat": false, "reportIllegal": false, "addToDocuments": true, "removalNotifiesAuthor": false}, "group": {"id": 394905405064438, "name": "Planlægning af sommerfesten", "slug": "394905405064438"}, "polls": [], "title": "Hvem tager sig af hvad?", "author": {"id": 420347805988070, "name": "Karin Holm", "isBot": false, "avatar": {"large": "/api/v1/media/letter-avatars/K/5/256.png", "small": "/api/v1/media/letter-avatars/K/5/48.png", "medium": "/api/v1/media/letter-avatars/K/5/96.png"}}, "viaApp": null, "appCard": null, "excerpt": "Vi skal finde ud af telt, mad og pynt. Skriv i kommentarerne, hvad du kan tage dig af.", "bodyHtml": "<p>Vi skal finde ud af telt, mad og pynt. Skriv i kommentarerne, hvad du kan tage dig af.</p>", "bumpedAt": "2026-12-07T13:43:31.159Z", "comments": [], "editedAt": null, "isHidden": false, "isPinned": false, "isPublic": false, "broadcast": null, "createdAt": "2026-12-07T13:43:31.159Z", "permalink": "/grupper/394905405064438/opslag/247743608054827", "reactions": {"mine": null, "counts": []}, "bodyBlocks": [{"type": "paragraph", "content": [{"text": "Vi skal finde ud af telt, mad og pynt. Skriv i kommentarerne, hvad du kan tage dig af.", "type": "text"}]}], "bodyFormat": 1, "replyCount": 0, "attachments": [], "authorBadge": null, "isAnonymous": false, "publishedAt": "2026-12-07T13:43:31.159Z", "isBookmarked": false, "viewerLastSeenAt": null, "authorAffiliation": null, "anonymousAuthorRef": null, "notificationsMuted": false, "unreadCommentCount": 0, "topLevelCommentCount": 0, "dismissedLinkPreviewUrl": null}', NULL, '2026-12-07 13:43:31.159951+00'),
	(567254309459191, '0299c1fd492d75c83c48a233d5b92ebb', '71bfcaa37c38b33c1d7760d333303790afe7452f27b2b5d573f913fe4ca263f9', 201, '{"id": 953736676865112, "can": {"edit": true, "flag": false, "hide": false, "react": true, "reply": true, "delete": true, "unhide": false, "reportIllegal": false, "addToDocuments": false, "removalNotifiesAuthor": false}, "depth": 0, "state": "comment", "author": {"id": 567254309459191, "name": "Mette Jensen", "isBot": false, "avatar": {"large": "/api/v1/media/letter-avatars/M/4/256.png", "small": "/api/v1/media/letter-avatars/M/4/48.png", "medium": "/api/v1/media/letter-avatars/M/4/96.png"}}, "viaApp": null, "bodyHtml": "<p>Jeg tager pynten og laver en playliste.</p>", "editedAt": null, "isHidden": false, "parentId": null, "createdAt": "2026-12-07T13:43:31.172Z", "reactions": {"mine": null, "counts": []}, "bodyBlocks": [{"type": "paragraph", "content": [{"text": "Jeg tager pynten og laver en playliste.", "type": "text"}]}], "bodyFormat": 1, "replyCount": 0, "attachments": [], "authorBadge": null, "isAnonymous": false, "publishedAt": "2026-12-07T13:43:31.172Z", "authorAffiliation": null, "anonymousAuthorRef": null, "byAnonymousPostAuthor": false, "dismissedLinkPreviewUrl": null}', NULL, '2026-12-07 13:43:31.172105+00'),
	(420347805988070, '45eaac090453af06fc1ce9069b10c6f3', '4fde18c6435ffdd9fd22064282a28bcb3ac30f491b5739f4732efb0b2706b460', 201, '{"id": 678344682742843, "can": {"pin": true, "edit": true, "flag": false, "hide": true, "react": true, "unpin": false, "delete": true, "unhide": false, "comment": true, "makePublic": true, "makePrivate": false, "shareInChat": false, "reportIllegal": false, "addToDocuments": true, "removalNotifiesAuthor": false}, "group": {"id": 286965799437461, "name": "Digitale frivillige", "slug": "286965799437461"}, "polls": [], "title": null, "author": {"id": 420347805988070, "name": "Karin Holm", "isBot": false, "avatar": {"large": "/api/v1/media/letter-avatars/K/5/256.png", "small": "/api/v1/media/letter-avatars/K/5/48.png", "medium": "/api/v1/media/letter-avatars/K/5/96.png"}}, "viaApp": null, "appCard": null, "excerpt": "Husk: når et medlem ringer og ikke kan logge ind, så spørg først, om de har opdateret appen. Det løser problemet i ni ud af ti tilfælde.", "bodyHtml": "<p>Husk: når et medlem ringer og ikke kan logge ind, så spørg først, om de har opdateret appen. Det løser problemet i ni ud af ti tilfælde.</p>", "bumpedAt": "2026-12-07T13:43:31.189Z", "comments": [], "editedAt": null, "isHidden": false, "isPinned": false, "isPublic": false, "broadcast": null, "createdAt": "2026-12-07T13:43:31.189Z", "permalink": "/grupper/286965799437461/opslag/678344682742843", "reactions": {"mine": null, "counts": []}, "bodyBlocks": [{"type": "paragraph", "content": [{"text": "Husk: når et medlem ringer og ikke kan logge ind, så spørg først, om de har opdateret appen. Det løser problemet i ni ud af ti tilfælde.", "type": "text"}]}], "bodyFormat": 1, "replyCount": 0, "attachments": [], "authorBadge": null, "isAnonymous": false, "publishedAt": "2026-12-07T13:43:31.189Z", "isBookmarked": false, "viewerLastSeenAt": null, "authorAffiliation": null, "anonymousAuthorRef": null, "notificationsMuted": false, "unreadCommentCount": 0, "topLevelCommentCount": 0, "dismissedLinkPreviewUrl": null}', NULL, '2026-12-07 13:43:31.189989+00'),
	(612529078498340, 'd0c5d11405d81c764b1bf91a3ce44c7a', 'd68f1ed7dabe5471461b2c021610c8fabd1711e34a1ae1662c35efab45495c89', 201, '{"id": 200693808174109, "can": {"pin": true, "edit": true, "flag": false, "hide": true, "react": true, "unpin": false, "delete": true, "unhide": false, "comment": true, "makePublic": false, "makePrivate": false, "shareInChat": false, "reportIllegal": false, "addToDocuments": true, "removalNotifiesAuthor": false}, "group": {"id": 889830505899109, "name": "Fuglekiggere på Amager", "slug": "889830505899109"}, "polls": [], "title": "Tur til Kalvebod Fælled", "author": {"id": 612529078498340, "name": "Søren Madsen", "isBot": false, "avatar": {"large": "/api/v1/media/letter-avatars/S/10/256.png", "small": "/api/v1/media/letter-avatars/S/10/48.png", "medium": "/api/v1/media/letter-avatars/S/10/96.png"}}, "viaApp": null, "appCard": null, "excerpt": "Vi så både rørhøg og skeheje på søndagens tur. Næste tur bliver i maj — følg med her.", "bodyHtml": "<p>Vi så både rørhøg og skeheje på søndagens tur. Næste tur bliver i maj — følg med her.</p>", "bumpedAt": "2026-12-07T13:43:31.226Z", "comments": [], "editedAt": null, "isHidden": false, "isPinned": false, "isPublic": false, "broadcast": null, "createdAt": "2026-12-07T13:43:31.226Z", "permalink": "/grupper/889830505899109/opslag/200693808174109", "reactions": {"mine": null, "counts": []}, "bodyBlocks": [{"type": "paragraph", "content": [{"text": "Vi så både rørhøg og skeheje på søndagens tur. Næste tur bliver i maj — følg med her.", "type": "text"}]}], "bodyFormat": 1, "replyCount": 0, "attachments": [], "authorBadge": null, "isAnonymous": false, "publishedAt": "2026-12-07T13:43:31.226Z", "isBookmarked": false, "viewerLastSeenAt": null, "authorAffiliation": null, "anonymousAuthorRef": null, "notificationsMuted": false, "unreadCommentCount": 0, "topLevelCommentCount": 0, "dismissedLinkPreviewUrl": null}', NULL, '2026-12-07 13:43:31.226534+00'),
	(129839559312542, '21ff0b177607a4713955bfb4e275b3c0', '2c8b196efbad0a5dad8105e95e211c797efcdf75fc691c2f9f3bae730a41e2da', 201, '{"id": 288582671271047, "can": {"edit": true, "rsvp": true, "delete": true, "comment": true, "rsvpGoing": true, "manageEditors": true, "readDiscussion": true, "removeAttendees": false, "manageAttendance": false, "requestAttendance": false, "commentWithAttachment": true}, "faq": [], "muted": false, "point": null, "title": "Fælles løbetur rundt om Damhussøen", "endsAt": "2026-12-11T10:30:00.000Z", "groups": [{"id": 345021995418695, "name": "Løbeklubben Valby", "slug": "345021995418695"}], "listed": false, "myRsvp": null, "series": null, "address": null, "editors": [], "capacity": null, "coverUrl": null, "isPublic": false, "location": "Damhuskroen, Roskildevej 339, 2610 Rødovre", "startsAt": "2026-12-11T09:00:00.000Z", "createdAt": "2026-12-07T13:43:31.253Z", "createdBy": {"id": 129839559312542, "name": "Ole Pedersen", "isBot": false, "avatar": {"large": "/api/v1/media/letter-avatars/O/0/256.png", "small": "/api/v1/media/letter-avatars/O/0/48.png", "medium": "/api/v1/media/letter-avatars/O/0/96.png"}}, "groupless": false, "hostGroup": null, "isPrivate": false, "postCount": 0, "inviteOnly": false, "openSignup": false, "description": "Vi løber i roligt tempo, ca. 5 km. Mødested ved Damhuskroen.", "locationUrl": null, "rsvpSummary": {"goingCount": 0, "notGoingCount": 0, "interestedCount": 0}, "signupGroup": null, "commentCount": 0, "goingAvatars": [], "coverUploadId": null, "viewerRemoved": false, "coverSquareUrl": null, "descriptionHtml": "<p>Vi løber i roligt tempo, ca. 5 km. Mødested ved Damhuskroen.</p>", "requestQuestion": null, "coverSquareUrl2x": null, "descriptionBlocks": [{"type": "paragraph", "content": [{"text": "Vi løber i roligt tempo, ca. 5 km. Mødested ved Damhuskroen.", "type": "text"}]}], "discussionGroupId": 345021995418695, "isPubliclyVisible": true, "myAttendanceRequest": null, "pendingRequestCount": null}', NULL, '2026-12-07 13:43:31.253629+00'),
	(203295283606547, '7a8851b566a2c21096360a80d0bf30fe', '299b8523a57d6235d24c0bb46884d312a64e71ea650ba1a9c472cfb216ec2f40', 201, '{"id": 511220948182194, "can": {"edit": true, "rsvp": true, "delete": true, "comment": true, "rsvpGoing": true, "manageEditors": true, "readDiscussion": true, "removeAttendees": false, "manageAttendance": false, "requestAttendance": false, "commentWithAttachment": true}, "faq": [], "muted": false, "point": null, "title": "Strik og kaffe", "endsAt": "2026-12-15T20:00:00.000Z", "groups": [{"id": 162936746574903, "name": "Strikkecafé i Aarhus", "slug": "162936746574903"}], "listed": false, "myRsvp": null, "series": null, "address": null, "editors": [], "capacity": null, "coverUrl": null, "isPublic": false, "location": "Dokk1, Hack Kampmanns Plads 2, 8000 Aarhus C", "startsAt": "2026-12-15T18:00:00.000Z", "createdAt": "2026-12-07T13:43:31.427Z", "createdBy": {"id": 203295283606547, "name": "Anne Larsen", "isBot": false, "avatar": {"large": "/api/v1/media/letter-avatars/A/5/256.png", "small": "/api/v1/media/letter-avatars/A/5/48.png", "medium": "/api/v1/media/letter-avatars/A/5/96.png"}}, "groupless": false, "hostGroup": null, "isPrivate": false, "postCount": 0, "inviteOnly": false, "openSignup": false, "description": "Vores faste tirsdagsaften. Kaffen er gratis, kagen koster 10 kr.", "locationUrl": null, "rsvpSummary": {"goingCount": 0, "notGoingCount": 0, "interestedCount": 0}, "signupGroup": null, "commentCount": 0, "goingAvatars": [], "coverUploadId": null, "viewerRemoved": false, "coverSquareUrl": null, "descriptionHtml": "<p>Vores faste tirsdagsaften. Kaffen er gratis, kagen koster 10 kr.</p>", "requestQuestion": null, "coverSquareUrl2x": null, "descriptionBlocks": [{"type": "paragraph", "content": [{"text": "Vores faste tirsdagsaften. Kaffen er gratis, kagen koster 10 kr.", "type": "text"}]}], "discussionGroupId": 162936746574903, "isPubliclyVisible": true, "myAttendanceRequest": null, "pendingRequestCount": null}', NULL, '2026-12-07 13:43:31.427848+00'),
	(613384468505798, 'cc8fcb4044b663eee97b5f6a2d32284d', '716fb22a0d4e6693a62ef219126821d7e6fc9060cc2adecb88484e1b76956974', 201, '{"c": 120572821906481, "enc": "dm1.GLckZf6PNX6oUrtYptZn1KLfmCwWmGgZjV8uFLz7K1uPO7rAf8fh3kz3bAoQ4zcgIBcRpSm21epRkqk7xtYY9kZ3EzQOvz91qonAp330TXvIYb3q6USi2PgjzZy5AdrNpSjDINupnSfMkXtySMAEzzVhdg1FAl6TdAElf0Y3QK8X5MH0BMsPeo9kas7quvFWzoeSG5eHuNJaWlVGIs9O0xMoQIWP5vbAgfOSICoJ421kYjgpysh1t-989irvqcmYa0O9CyhPFs7W0J1KZpF54lYhJRXG-_klpdHRbSLYmTn59uKJsj7k_3_kRQ1NOEMLdieKH2hMN8cwa_PsahSNqyh6hqRIjpyUBs-Ud5pvgOi7tc00Cvf9iQMD7mEqe9JARJdda5Lrc5QVGxtw6s36k-sS7MkwM6Bv9Tavunuc8DvSiLcV8jMMHAgzpEHbLptx4U-qK1g7dep2oz2jDFdWYaI5L1ll2rbQl1oDoset5nDhvBlkQKUhd6u8j0l3W1y3pY7dnAamwtoXbLnb_oZEK8BOVD1ZEw953hnPl2jHhxasN-8zuNEyb7haJikOq9e2Ymy1Wq1eAikIKt-wezym-IVoDHH1-JcRDSEPtWt04wee5Wu6CRUH5o77K4abNjLFaj7JXcyniG2rIWlda0OaZqWCmZlRXBmEkQD6SMcEnwPWcgykf8_dKszceYMYGidEU6SJ3WeDUt3BvpFqbTsKkYLvMWw5vac8k0Av-ylKrsHnM5f7S3ZxfiissS3lUdmLY7R0O5f7IUkp5xK7AADBq0aRNz1Ea0KKG-rx6Vszm8f2SFujWNscIFOKP9b6f2XMlgYhUnKD6rKw4Pajt_LSws7UwVK48DOMVgPK1HZIEEJmJff2LZ6zYCgHautx6xmiWsoLHq5F8ZTDSECM0J77bx8_63FQOIRWYPQkHSA9VSNsBnxYJtFYTK_fgruq8zvN7IipNVF0zL4LHZq3jukFuq_gHL4PgzaJAeUn5EGSSc_i6CX3pL5AZ84cU10nXMql3id2OP3mbVejwr_mBJiq-IDLH6rJCZzqn17wGpMsv0f-cuI4Wkr-68Oy9NZcBW_qKQpikXeqfKrGpneTyOX9s8RBRZIprFDAnJQIQB8nxupNPezFIokCLhaomaI2XAbdlY-RBto-__xIqI1ssZ0Mduki8U83ZhlijUb0O386-gmmPAMw4m93ccCoeQ2nC5W44Qf6iuEHaiNPqiLibLuufFtKxVOQwW_82melRbuKirWhnobzod2zFLepBjWLo_322ANjAqxnWywiN4ohI7Ii922c8EhsUi2kQY83MBi-lqyMFQELQhjQ1pGsC1lR4X9mEBz7xjliuXDJ8Kn2XtEv8xox_tqVh5AllYJNzYBwzY-oiBLhIkfOGYYqE8dCabbXuvmDa8krIWxy0hzqfclRzeDgOCxGIWLaGXBdD3DTcpasa3I2q6Ix60VlhzBlVIivHjpPmDVQkrCm5SqjB4jevH7pOO0xy9VfVOHLVmtVqOJJU0sOLlw7YNBaCzaBqKB7a3M5KP9BDAJPSC_4ZH1CVdAiTRlmdMkuC3Hp8yJ_9Y6TdXAD_zJPpj9yRDNH_l3qfZaSFCwkpWqN2dcUEnmEfrIn4v1VVNBwtfDBwM8y60AIj78zFPO904X-P8yOkj3uOlyRK1XmuGe8__USuSjgzbOUlytBKZKcWSRvMEckD2SJ1NfTUOZcIyivyMaOBZRWcFdxL1DGaBPk3wI4p8JGaAFlHKPHWWsSE3mrc5zdrS3C3_cKBu8_p9PoCoEyOvpOEPE_HNxmn_F7-V0Mi1EIG5VO97LKZMR0IhOde4S8KDmK03WBzLnTin2yRo1H3mHEnkawCQdeD4XCrGDLE137usF_JOsjqdn7gpK38PKBz5xmSpldIBDHSqfrTX5DZ7pTgOvdKm0EXcu50nk59BvEeoQvHh_HrP4Ac8OjPXwjTWnzFXrDKqhaSHNx_WmMiQThCymBDPS4FQ9bT12pcZj_w2ydYjV6c9va7QM70Mv1VRLVu2GHkuuX-IXXtlOBWbVkKmDEvAoto6h5ZUoqls--o0jQ-4eUx9myGaIf68YeZTuqV4N9KFjrG4YqNl8CRp3kbceraorr8K2c4_CC_bDO1aw48dEfo3UJfHp8q_XgUrKdlauimsNAA1IsnE7-yuNXuv7ETsEVqEnPd32sZZ08rJbfZ90H2JmF6uh-Sap4HbNAfNGkMe1XT8W32aVO8647t8E8E_Zv0PjlUGdb6_Ur_vzT23WZmLmcYub1240cxTXQbN8i59xrgcmgX1mZpHjSbKbJO-n3spagixwi0XzsgTC3GUW_mDwYlR5VWYH9Mu1xg69SyHVLD_CB7C_1YO9w1KB1i90WZXz0_CLjkx7AQbo5CHT0ELTrlALIfe9ySsK2YW4OGFfXTx_6kc2JwpQKp-J5_fuC5834POB1bAeZgzd8GZT2vyRqp1ENBix9xbHBuydI9J2xKDNnX_mInYbpmdZHG8fKSn2s97vQMW5xU50B5_sceglOKxkrStFW4ih7Z_VW0vTyPCabOjp6xITroMWvcIWjP9H9OE-Pfq8Xi5Mz5-pK0ifUgnkB2Pa4jysDAqM0HH6ufVBpVtL8Pq053Z5UYy9Dbym0dMrDgkFMw0zvjteDCAj6RfNMNwxVQ45hsOMNHBEtMa2dtZ-G1g9LkYjT_1gDTK3EUbDBmWm4Q-_ZkYs42RjoM4PJnwK4Nj_fCduW5-u8HGV9fJQb83z1Fenx1NdXpCA83ZkhXZILhbveTY8KgAyP84eu52Ml6YHmiQrjb2ouFzkL8UzQHgFNP17TSEywH7ryKlTAdEbMGR01hEVa7G4rBrWNNCq-HYj8D44mv_Jny5mk2jDWf5gw3NW3klRGIDPvYTFzwKOQjFZCCpq-GC4FoxlMWKPDDqtp_GI75YarI5Q3SdzVi6n0ML0u17GOu5i4JhNsQLVA5xvIR_EzrDWFL3YIU0zyMRsg7efGEhVsQXQy5C5kXn_SFWJIxonpnJQa-DInRzCTVemUGr9c8iZLVkjXlDHA2esyksUAsk0QVEUbluQ771WBMh8kcSuaPAB_r-3Cdyz0n3Hz_jKw0fbFBN_OzLybI_vk_p3xyQpT1h7nn5ZyG5085ReFnWIOly-VTkMtF-CyzlSRIXF3S43IvAXPkrGr5tEDkN1k2zw3Qln4u0dWmUoZ_Lnv280gvcSJ1W4JbFZIiGavke3icwcK7KyE4ON2d73wmoQrrSm-bpfJQXlUXxUznvu_3lfMLIi-aeIUJfGuyIE5qAdcc5LhKJ6-ywV-Z5Q5Tct657dzN9mEJLwKlS_pnWizpK-QVgyAZScWnbVHdmqcnQQRU1NLGhCoZB1Vcb58qJx1atnEic953vVdyOkEivJ3ZKihrNRg-FhpIBGnMk9coGt23Q9RbjDNbZLLzxNsjZY6_UFiniPNKh4_K2J72OloW3z8UleCWaTrPpjYBhtCX0fzO2Y_gMCWBzHwrUTizAO1XmrbTyq3oDuBfHF0H4F1Qo2bA-FFtyIw2wjt1PXqD9EUiVqE669VlBg27yov0AbXOprc-wM4LZZdmq3KwHEz24AfvNgu3kCVM-qZE56wOyR0Y6ytaRZ3xUXUwrjJREVMtUoPz2RiuvZrul5HI7JpIYp4AOXUd296bgy63-qhtaWdZ_6pDUY2qjEKElTndUOfF1VrCZVWfZJFgsPI7g7-ntTvojn4sA7_17YzT355HDWf0htXwglSe3--2m3I66Qvh_J9ShliCvEkOtyWYWkqJl3KGJTwtIDyowpOF24eA8Z6ucPcrq7lQcY_r4v8PtvkgEuEqDqFDqhtKNPTVxd48F8sh3HOj0KUPy64IoWN8QvHs9sJ-o-dwscHgLSwtfbYwT5U2YtPtbN1xqa0V9MHlBOhpx_rTJaqTF8QaEU1nTtv3YBZmXXH6WIa48q6yT4EPlO0tijFJXhFygf8gaeCdO-6UCU7T1isAnrGVLYqipFV83Q77VnsEIcZQMQPwiJRl-89uLubJW5BKjOt8VWPBs7BGHquUW_OWl0hABHhIBpPrMmsdrCvjK6bq7zVnxUJRekDHyiv_MIFPEOS2YHnatEtWh3bWcx4YJhyZsdWznDhm5FqZiNMQPvdLVLNGIUg9Ce6b7iMZJt8woJh6qH3lh_Izh7n3MJ7"}', NULL, '2026-12-07 13:43:31.547563+00'),
	(567254309459191, '1500103261dd1ebdabe2b407c8dea35a', 'bb4dae9a212441f28de0c894a64f947afb674993f1362ba35f6abec545a1c73b', 201, '{"c": 120572821906481, "enc": "dm1.pPqdY1chIjOFebTMGRI9lrY0MUTrQfUNnA6lT_YJuIwJ83yXX8I5qxKZ-inuLI7a-4xyHBNb7Koo2XAMThgMAqPmNJWws69cWzU5iGIuBqdPs_S8B42H2v8Hp4Uk-m5NGdvSz5NtozEE2okgbkLqc1RvTGYEvbAMRAsQ1bE1vdCq-eJJpV7eFvlJELhJO8H8TdKoDq5Vmxr9y5wYFvMNfwKCJWDWzuA0FTq9Iu5I5psLWwElU7T6NyvCDGC1njQBrzu8r_1W-2KUxoLnhD75UYAu2eUFGaIP8aMi1xFLX-JteIi-MrCCKA339htcxlk2D3faV2yFXHPzXC93dH-oZ_cIC2eDo6WtUGx3k3Rn0fW9IPM9td9Rl4IWXY-TqtPhAlvOw6V7r5S6-BG7tSO_Ifhf1KM9tzQAROXX3MMLD_PcMmM_hBEaXADS17n4CnyQDfhmJE4D0Wauv_jkfa2U4VWSUJ1VUvjCEbEVpucaOV4OSWin9vkHr4kXuv-tgDy6P-WYrLZ2RsPPUx_E8WfO8zRhFNA26f71WlecjCMrx5XkqIf5hwZ1asR0rkekchV53E5CFLpctSIgWQpvs7YcO9w-wT7k21Lrh3QkWbxg0NIV9PDN9Ek7weqlQAOYmNgG7920jJ5_kSJXm4tWbtmAWXTzvXkNKBk8EMsCSmkP9qbeA8AkHePql8YCs1YVcUV89cy6i8xHUtT42t0wqpsMIsA1CK0KfsCo3jldyVWXTpOia8c7VbhMx-Rx2C18XalKeJ-G3bNL02AwrrriQmHzaJ1HNgqDopawfeKHGzvC-2gi-75bjByHEbAdnoMHqHEztcG4B5EzQWx2Yv4nQXzxvA5Nvlf-nRlHXUUv2rL3QpPUoswcG3YdUoFcFrEarkd3HfmtcB9gHyJgbfBn8UI5rXQ7HSOEmZ8juT3fQpGEBRL8gtqak9qNNSgEBmgndRpkEbRZpEAcd_UVLK_s3VCFWIIrqLNd46xjXHAiBHLmlKyCLd4k4jPxw7N34OnNinv1nxoULDaRvhWgtDfC5t9V9aNTLJ1rBBTfR-liarIz6k2TQtZFwxcZzlhU0ikqk9bQWgqgc0tGiV9DJBdJuP-p0Lv_zWn1CNm8US28TWYbjopAgQDBboL2e5pxCevJtiXslNCflDIkrDz99UjSpBImD28dM-9vQex6e2ngQqYMnsUIRSzi8rcL59YSMvTjb7537u17pdoVBGnxYnbTr7MGwRfGzdKIHJMHtJJFU1mwFLTN_Ha_k_NRiZk7yduGcRwlCkbN4d5DKUqikkULX04b88Y6iv0iG0mLEQxTOSiAWxbUHCcWDao31W6X9GTDGDiF5wnTX8TZfanQFJxn4gLFpFEQ64Np"}', NULL, '2026-12-07 13:43:31.599136+00'),
	(613384468505798, '0c7eb996193f6ecfdf7801c4319d3a66', 'ff3459f632af906172bf0ffa6e29ae64125eb9a4b4a636540260976dca7b42a7', 201, '{"c": 120572821906481, "enc": "dm1.qoMJE-JpdXUVW8tu7YYEQUsWXnau7EIMY0Hvv2t69hHXTu0_J33kP0SYb1RBaN1-sEvbfKTMnfeD7J-K31s210cih9nQanSylxeXGbI4n3gPgL98CbBeQ1RlNtPwGBOZUr_UaXd8IP8kmyDxYtiehQ1PGLvxUdQ8A-Scr7U7iC1td8daGOTK9Xlj7Q2KAH6lll_0cMLF-jcdjVrBZ5YB-ySl-yzvNVwiLAfJUSnvONMJzTOeTtRe-UsytTFzgEwxSfz2vXFIVUV-WHn-krh5QbbL997QfEXL8CCAKYQ9FKNbaeGhdrdk4njhey89A6ANfe9D6d584zpkRmkW0X56MkoIk-KyvziKJSMTxty0cAEhxnhICm9gbNtOox_CZoSqJlsOXJzpTe-bRvo3bzxoRsTafRgAHAu4fQKDr49H1LS4wulIH8Zmz8HSj1ScJF5AKaJgOaAsTxkkxDp-MRqKZFKppQaKc1hYD6HaI0-w9Uf6WLc9BAetrDDpdHz37wfgzWpi-miHXvVHqCLqAYhSFBIfp9r-Y-i6Wy6xQo6k7In7QBbEh7oT0BGMeTKxuIGew2w0OHpi4KV3BkJGTHC1CwJsHqU6ovAyZYqKfmTmacfmR95RTvRdVlnO8fexqYR48BcOVlZ-E4kl4M3P7KYCeBJmX867XB_kTRaSEjCl_JrxyobKZUVMiAa_bmyz8O2LnGlOG2YcJKHqftjRy8LTCKGHSuzEksUXXZUv_bDsT_zx-wuOpj5vzoSfI_d4eoEI_8AJWq56HiGk17e8GDXcXyu6WkX-ddyWTIH4juPHrUQkBEIa4e4Eq7as96NfPTXd1zmSkscvH3uY-COWPPcKf2YFamfN2gkWDQP_b_E8ssxjK478CPONuurGKUW-lCSCRhf2J6bUpi9hCI4AjEy7VE8AvK3mlKZ2k3LjErWb99xIn1BqaGwUsZth0oPTq4ynrTjBYVnO6u1w1RDxsOpcbcKTxXwFQ-eLqcu8vtsOl1Wz0TDZ4lsZQYHU8xk6ln7qL3zuiJ7saCbfWy6XBVfsQC7-btHZCJyoyZgWKeNOdJH-hEpMrTCHzE3KUJNWxKgup7HO90Rcg-SviQuvRJxwzbAIbWDht7fNTZcS_lpc8odaT5OxSywSisi6ncAfHF9v25TPfjQwKbQZk6UVoXeTV7_67fO52j6jlbBpIN0q5XrQVFq3lvgjc9RIdD6eyi9MS-m3lBl2R6zI7AEeL2mY9TN3_m_lolKV4-_d9NEhmRMPz18uJj-9I238kMxyDH2W4Dgq-rZhZ1C67vc6mOS5PtMkgpLmzwYcziIoLqKlZCm3LILjYyN4"}', NULL, '2026-12-07 13:43:31.620943+00'),
	(420347805988070, '6abfe533f73a4b37f79afc93da384b19', '671657a097f056e405fcf542d3c340329d7218e5d063bf10243799aa258c8ea0', 201, '{"c": 803339480614104, "enc": "dm1.K81bBQuTsvj7hGCxXEFViidEEAmp5sAvJ0xCH0QSbfAeh3pxuVmO9s1A1Grjo22rJ840O1cBdXLAppcPunYl5E5uCxolFUQOva0SaUYM6D4iOnY3U3JKQYLv34dmvlVepWZP0W70Nvly_SIWE4VT7c9nA8K7Zo0o85jhrnHVp_ze0Y9mmC_mRG1LMvE-nt23n7kgPae2Q2u_r3DtvhQkpj1hAh-n6wJVBOyUt5ZvYpldiysk1hQcV5-DkJr87ui_K6z-G5g0qcMzTLKoLplb4CEIiGZ6LUS5TR6n_23VHDio8yqssyeaUVZZUHppX8boRBmaXo_EF5Ia-wtk8cGnkygyujgXBIKLTOKz6wv_w-Ffn5GdnGNq3QdJ8zpZd8uBsjJR1lxGHfkM6onUkKiGXhufHNJI0bdLW_RRlfxI0mzQv10BtcDWxygkt7AOjo-AzL_CQLhk1edstb_ZsatTzfQM9Dw0L7bzuTXm11QcKQ_ahgTh6WqyCDdEyfT3gqqe-GKpKDfY_qvQ-OMI6XK9d-lFQN2vPSwUUpkOWxuG-C6qaNFTAPOa9eaLe0Qy-bAlNs3DijJvaPWiaVa1G53PEMqKKXPLsiVCvRNNd4JIPQG29KIgTdzwSRd-lhEmL37xWgmzQ4o7_bUUom63yDSxCJ30Iwv-X32nQLpeHKstFAPb2IO9VogZs63oWfezWh9-y4I017l75nS6OJIjEjNT7OOkZRZNdJlsoRJWtBh6yRS3cRHLnyuDVLBfTs7hjG5iMogwTRmKHBoVQUHriYMwJhtU5qjAUahplZkNpDuPwR6_JL1xJhS2Opqt4pmwju6MpPf5ljUbOsPohUWMQjO2SCOB2kexPIT8xqy7t_H6A5zAsbBpimhWSXHcMLjtoZyAc9OdpoG4De7qoCSHAcFOyFztN6IZC5RiMz_WaeuuQKLoqQIAacBq2Y66yR4Pt9JJ203z1qSORWZ8pq-MLZDoprR2tEYQ8u5P-E5jUBR4tjI3V3EFWti4u1W182KJGNuxo_x3BG5m6SjFfplpCoUsY2UStpqvhYLQ7WJwisy26TV2GA5NN43sjebAkf6Y2hx7rv6beeBATUmelIVo-cREoFT3dpomU-FtGi-huDsyOguUNXWxMcB9zg4D0_Cggl54JAomGGlOeLiWSVGAHPTW4AKnUnqxMcvnFjzbl-p5kt3yDlJFFEsk4CMsAbBOpJF1QriILQqwx9YbxC7o6jJ0zcNhN6yrKanyW0pwiQm2dVdmXLeRPlhzzze7GhRnKVhPFc66ai4bfHRocoNg5-o--zlQsEoCJ6D6u39Nta8ZBq80xCdFSi5sCIP3UvN6B1_UePbr7d_DDBK4Ec4VXDFtQMsEKdtbByNU4dgfS7hDJUaWZWuYdC6Gt5LaOs4ctSFJnA1yQJXX9fF3GLEWmnYDliY18-IaICcCx1QDSoEat5nuF9jMyG-MXAwt7AQzq4pNwreXHcV2GKP8Y0xrM9G8RXL_mhnwnDJmZU9eekeBSP3Cd1f1MnNNdNomtJsyI3aZJC523NU5QIpxi4DxW7n7V-VWKxKmSLn5g9jp5NmCz5ZPDpD8reUmYARlIi1QrUGTZb3iDCFbuUyPs52Rxvl5wJf6pIaOncOUIbMI-KqVET6yidrHrakK3rt_8AkOjrg5kvFxubrk99S1coMyBw4t6EHom9EhCNe2os49z0z_t6uiCEbw9UCtVrWo4JDbTk_ust6mPC947JL_BNSf71_qrjJKS_swCWNmcg6v1yR5uvjnUn5AtRKCr6alwP62FzvK4a4Ycvg0x4lMUHIfspDbGd5CHCOie0xjM09_siXaAsIRNietbEafD1LEM7bhLwb7QBaxwn_U_V692CBAffVOwOLJhWu3DHe3wpQE9IDJi2RgIv33SeCQ8X98tcn8da5qErao9W_-zbXiWoRhDzo5FBKl2CENB81Um4Z-iPepv_nXiQ4DBNmI_PfmChBcdNJ4cQSRfood4MNsrlG29npRCpGFbw4fzepDX327CqykLz8d_iaomCgAAfLk0D_zjrMdwehTT2-R1hPtjGa1xtMIIfqThtqOo_Yh7t_oLS7iONxmUXv4O6VC9yGcTplwei4LcQrbcovbbyhMHHJEkGY-qPy73b6kdHR9YmJp_O-zfggVx9uxD7BA2gGS9kp9sxP35gdcQhkPW2koAID0DKzE7c1aJLUrMbzuoh2CztBFS59DfK9PpR8lR7IoFo32WeG23dB4MHAZzP3LuMbuWRXCOhS_j9HzxRH9JuU-FcPYXJx3RFoaN_9dV6_YDKrz9m2aE13M-n-ii3b8k4WBtOG6xnpBslWdtghpjT6ktGx4tNCQ874baOU92KbOJ_mBjhWxlxBnARTjUsEl6_7zA63xMc0qux6sybnamPecgh9FQHsu2plC_jOTL7_L4OT9HiNKonOoAo5xLrbiJfubilA_L61JQUStv4zOhnoaGPSddhzf7VjtIRk6YN-sfLRyjiHijJHZNUz0lbdXvU-TTjwwWQDG54f6NqB2FYeFfomILEMc_TArvE7v63Bm2Uj8bQzLOsgmBmjI9kNf3EF3Bb89Ve-Xy3g0WaEfbYFAX6s0BxpGuZYgK-OglHkYzNOrIUbXajSVD5qs-HVS6LG-iXrWrqynslT_u-IEPxLjT7ks2_Vo_TWPIZLEXoqDnqk9GKo58ZVSTArxEx-Y7hJldRoPk7Re6zC_6iIT16S1a31TY1-oqCCJKlMgcj6MOF9JYU01JUnybzofmm_IgBqa0qRrYPM8AkF0n-Se5EBMF_XGD7scXaKaGPN8Pvlf4q4MGgqpEjHKtzeBk0CnH06a-UYtGAPTHs1lYpGXFqOeQSKKf8vUIqkKgfHJ3kUnWhHiLpBKeL8-8n_KbIAbXkBICLOnVo9OueElT1AqvX5m78KutCpguqZu9IYLXiQFNZLIgiMvGQXOZT8hYhGWlgvrJOJyS37TTMeuIZ0yELVfMP8tKImY9AlDcZWHxI8qixbuwQAO5P4sRncpGx-630hab5QnVAbf169j3VWEOnM18GHHA7ziKjpdzQtIx7r6oOZsU-0mHldZJyIDb2sMmxIar30GV_dcoVbR22CibQpKFDZ3i6ZePxRkWCooAkm9Q_a0n7PnKcmOMVTsUO96KgLe71u-clvvH4SkdV0BpLD1b2MC7yWx_Z-cA_4sgO8OU9hHO7-46sPHUdAYS42nDzl5b61HbGQL3Q3VqqZjYbp8z6UqmSVse2NcYx7XhwW5GnxmDUINTPg9ErnTB6d3I-Vo0jvSN8wgABYBclqPXq16nKsTSuqt4g9oydovzZpPgWVsJs1rGOVA-uBWoVZNqOjtEluLx60SYOLFznyEoIq3z2zHYmyNqb0zClaDBz4vZBtFoicic-0hwCE3ARs_V8E9CejYB4LTSbIgCtJxAhBQlhacr5IJxVje4253QWAUocD5zdwx4AI5bqE4eRKRsBmCepg7K1dcy4D8wUZD9bMCSd-yc0mHvoclb_91hnzH56quEYCTu3aEPWih7C9tXc808A0T9zMTISGXeG58iWpmcels1-uyKX1jQ171j2DVzPIsCAknkYE2gD9MHxTqw_49Lngn5Jhp1hdnBRjdavYBnWxyb1ljW4itCTwGOJovbvYXi9trLExhuSDrPCFhkfn4FAoXTmBraT0IcYxctdmm2HeMugpbkxSIRFRr7JU4yu9E5hy3gocdtXzqbqHpShlVDQsmbyA0j3loqxEDVcIwJ38qx7qLqOCkkJNEoiOKN1PZ0YKijJ1QSO38Uw3fVH_YzJxxDVd3M1Bay36ssi_nvHl3zbSdfzS1qfLtMNA0OCY1j6vRotDOHZZ8f35kiP5BsF7-PPjRIIsvHa0GnS0QnshHg9N3hOikkR_2lU_zKMIyIhp3BWt2qZIYJrCc6a730l0cDP13ExhswBWPjfDYuKtl4R-ApxtRJ6CH4cl37rWTlQhhG3bfn_yhP59gIqtDY6dzGh-CSju-xaVYufnfvJ3b1A2HVl3hThLiKncgFv4dxukPiWl4nydgnAB6GN8-1MXYq5yUoToxm2l-AOBvPdTf1okOJa-3W2PivIbPw3xcRdhcuiEyVpx9U5kSkWAWdpy4BVIHisqKt5nfsanrrJohXaFcv396TGu9QKfaoFP1jzJJypnU8c81doM0Np-ulA6Zg0kHZaO1N_RmeGwpUceIicIb2v-9wLg6QZytXXEaxkMDIaiotTYoqC99eOYthM6bRebUIf5VegfYCvHRJ3HU4P68T22eBlHTTtHHOprGRVB0fsbtqOw7zHl_nD5BidHldKT-uANhHdm-1jviIq9f9Y8XgIlYxwRtbt5NOP6M0fYDynxN00analD-zGbUDrnQc9YggG8WMHWKrV2-4L4n8ssAS1RSOc4gUKAS9kPyrneh2GgU3KmD2S_LRHTMuR4qUoE4E4IiljQQ0uWxfyLNY_o5slPVrxQ-yiAi2ugRV1ULzGkcnbz2qe5cWKuepkfjgWrnf0WbDLOj3x688jHDLP-Cb-2_s-rnhrIIBGjZUTRWZDASyNu9XsinRBeGzDqpvdtFKU-yq3Y5lwpDAd7Koazx8OAnj5BKZ48v3RUt6pTE1JH9Bs92SGGOxIESV_EHZk_1H8d7QZq1isTlsHbU9qLo0vLhKFESvxGg2uHMwHYDdSZxMyKfb5wu2ApGnNqB0omYEAIKePW3zaQdHciCW4oXPO8yFa1omE39tnaDcwJTxfLWVMzqUj3rgfMYl49IL3SwXOmRCNT5YXe-QszFxaa9MbgOuf2LNTK7YysXCW5q92_pugEVfpnv0z-zzvSmduVKdCmHy1Nyut0wwqyYPCaGQhingalG0kELmqJxufMA3blyQ7RCqgC6o4EIBjlegKD1xnNb5jdXzCvwsuMbFCwQkbz5pjMfEc7ee2sXo46JARqX6glvcRq3eu2BusulYvAv_SSEZ1UGkpI_iEJicSyyUNABxtN_mh9RlazZejDdFsf78eeaIx1V6tRxVDAdSsnh99Z4JAto3iDlK31WudYZsnIFiQsuqWClyxhFKcBGshhTDK3ZLW85ONWaUukBJJ6vMFGv-aysxhH8c-u6Cp6Qjc-nRbJC98vY0Qc"}', NULL, '2026-12-07 13:43:31.637911+00'),
	(612529078498340, 'fbaff3684cce354dcba16de148568ff2', '0fc7b8f18153f51825cbdba65ade2a34482d5fc8d4ee1192f00c70e810ec6ef2', 201, '{"c": 803339480614104, "enc": "dm1.KLYqwihV_BB9pvDniG_mI0hPAhSQnxLK3n1NZjGuqlA_z4r5hUlUE4rdTobgwKdlx9MfSFrlQWOwKNw3TM1jxbhkB3jsaC7iueWev0l6TtJvd-bmkea4nVcvf8mw_P3CAW620eWXzf58Blg7GS5Z2OwJjRsUPePSgkgNO4AOgEAzQygMA1wAKQZ7lvchQcXzrEHTA9PWhVvPhNfl9wjNqCQQqJF2nxd-5T9z8LBXa9sO_Cg7C3caOGTXH2jmymrnY53GQ0UqIUECwypiXvq69-Zmtbi3o0VmPMomUaP0dh6HeRsPw89SWoXZRLGjUVR1jAi0W8Nk3NAcD1gbB146zhy2TNEaGqHdn1YKBE4N_CvDD_xEfLMrREVmOJVP1w4h_iIWvAgVNJEMr3tjQa2F_sQ9MPS63lf1OGLyARK9Fo_LAWkuaP7DdysqgBQp47jgDfZ43ntePa6OMjNHYRmk2d6niCplkt_opP__c2OJqhtH_niCeNVvCioxwfSKBar9hcSgv-BrGwfXcAY2KZmBTztPj6ifLKgwQ0Qf6by1_SAyHoaUZgHO1nJwvTb5Iu8gbIbaEFa5Oa_ZvBlqEd8zSzrpbHuWp8y2UGua-44N8Hr_Y3ju4wMSrHfmnIdNt6AOxNoCwYREVYUKOYh7UQQYs76lclzcjgJdz7VlLyHYQJVEPL7TMvyb1JflKMz0pq_-66BvyM9RQE6WfoPQUoqre2kTOFRlkX__CzAWpqlophV6pOyp0pHtuVnq7UrIw35ew7NvSxzanu3uZ4hdHzfXj0ta-OhsCR7PtdCQ-HAdY6JFNgottjVIMv-8vagJlOGz4-JlUECGRpbQ1w9IUXgVumVuIvovVIXhqbIdXVb-mx9H7FeEkIZCca89uVYI9fEcCnMSY8aYfSjhbOF_KkrPDaeZHHrKnePIJnoNVObmvEOolQHL9-2PXlIT3KcEG8wXkexQXxOnYWEMes4EI5jYgTLzSw1Sh3bOPidr0-7d9L1cOb-YKYskqoXhhpkeLfO77U4f3fs8hl-3LblOTDoreP11f0mVi5kO4PLwxOCi6vXhnH83H5R_PEedtBI4yAUVArAnPVoGeuCMj1WOdNUNX39zFwuAhC1ZEumJm_bSDUlGyRX-JqdsL82adb6LuWs_iniYA634Vj1KNGw9sp5u1NALYr9Rd7gJXaByr8vdwmLcvFtOh0NKmCn0HsvhgK1ysfjJV5SS8g"}', NULL, '2026-12-07 13:43:31.683089+00');


--
-- Data for Name: invites; Type: TABLE DATA; Schema: public; Owner: -
--



--
-- Data for Name: legacy_ids; Type: TABLE DATA; Schema: public; Owner: -
--



--
-- Data for Name: memberships; Type: TABLE DATA; Schema: public; Owner: -
--

INSERT INTO public.memberships (id, user_id, group_id, role, status, application_answers, joined_at, last_visited_at, is_favourite, notify_on_flags, banned_until, ban_reason, created_at, updated_at, welcome_dismissed_at, menu_position, via_event_id, suspended_until, suspension_reason, source, via_group_id, invited_by_id) VALUES
	(861992632841326, 567254309459191, 760154783278244, 'admin', 'active', NULL, '2026-12-07 13:43:30.277+00', NULL, false, true, NULL, NULL, '2026-12-07 13:43:30.270789+00', '2026-12-07 13:43:30.270789+00', '2026-12-07 13:43:30.277+00', NULL, NULL, NULL, NULL, NULL, NULL, NULL),
	(235531881030800, 613384468505798, 760154783278244, 'member', 'active', NULL, '2026-12-07 13:43:30.304855+00', NULL, false, true, NULL, NULL, '2026-12-07 13:43:30.304855+00', '2026-12-07 13:43:30.304855+00', NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL),
	(787525789492392, 203295283606547, 760154783278244, 'member', 'active', NULL, '2026-12-07 13:43:30.311392+00', NULL, false, true, NULL, NULL, '2026-12-07 13:43:30.311392+00', '2026-12-07 13:43:30.311392+00', NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL),
	(187085623805078, 129839559312542, 760154783278244, 'member', 'active', NULL, '2026-12-07 13:43:30.313871+00', NULL, false, true, NULL, NULL, '2026-12-07 13:43:30.313871+00', '2026-12-07 13:43:30.313871+00', NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL),
	(711551484867606, 612529078498340, 760154783278244, 'member', 'active', NULL, '2026-12-07 13:43:30.316097+00', NULL, false, true, NULL, NULL, '2026-12-07 13:43:30.316097+00', '2026-12-07 13:43:30.316097+00', NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL),
	(448514506712273, 203295283606547, 162936746574903, 'admin', 'active', NULL, '2026-12-07 13:43:30.324+00', NULL, false, true, NULL, NULL, '2026-12-07 13:43:30.320598+00', '2026-12-07 13:43:30.320598+00', '2026-12-07 13:43:30.324+00', NULL, NULL, NULL, NULL, NULL, NULL, NULL),
	(271204684518589, 567254309459191, 162936746574903, 'member', 'active', NULL, '2026-12-07 13:43:30.339356+00', NULL, false, true, NULL, NULL, '2026-12-07 13:43:30.339356+00', '2026-12-07 13:43:30.339356+00', NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL),
	(838892829832270, 420347805988070, 162936746574903, 'member', 'active', NULL, '2026-12-07 13:43:30.342184+00', NULL, false, true, NULL, NULL, '2026-12-07 13:43:30.342184+00', '2026-12-07 13:43:30.342184+00', NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL),
	(271891632477218, 129839559312542, 345021995418695, 'admin', 'active', NULL, '2026-12-07 13:43:30.35+00', NULL, false, true, NULL, NULL, '2026-12-07 13:43:30.347272+00', '2026-12-07 13:43:30.347272+00', '2026-12-07 13:43:30.35+00', NULL, NULL, NULL, NULL, NULL, NULL, NULL),
	(927006712718466, 567254309459191, 345021995418695, 'member', 'active', NULL, '2026-12-07 13:43:30.363772+00', NULL, false, true, NULL, NULL, '2026-12-07 13:43:30.363772+00', '2026-12-07 13:43:30.363772+00', NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL),
	(904711682901081, 613384468505798, 345021995418695, 'member', 'active', NULL, '2026-12-07 13:43:30.366119+00', NULL, false, true, NULL, NULL, '2026-12-07 13:43:30.366119+00', '2026-12-07 13:43:30.366119+00', NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL),
	(148655582839822, 612529078498340, 345021995418695, 'member', 'active', NULL, '2026-12-07 13:43:30.368071+00', NULL, false, true, NULL, NULL, '2026-12-07 13:43:30.368071+00', '2026-12-07 13:43:30.368071+00', NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL),
	(731247801349199, 420347805988070, 394905405064438, 'admin', 'active', NULL, '2026-12-07 13:43:30.375+00', NULL, false, true, NULL, NULL, '2026-12-07 13:43:30.371931+00', '2026-12-07 13:43:30.371931+00', '2026-12-07 13:43:30.375+00', NULL, NULL, NULL, NULL, NULL, NULL, NULL),
	(926863094187097, 567254309459191, 394905405064438, 'member', 'active', NULL, '2026-12-07 13:43:30.388334+00', NULL, false, true, NULL, NULL, '2026-12-07 13:43:30.388334+00', '2026-12-07 13:43:30.388334+00', NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL),
	(362289126929650, 420347805988070, 286965799437461, 'admin', 'active', NULL, '2026-12-07 13:43:30.394+00', NULL, false, true, NULL, NULL, '2026-12-07 13:43:30.392057+00', '2026-12-07 13:43:30.392057+00', '2026-12-07 13:43:30.394+00', NULL, NULL, NULL, NULL, NULL, NULL, NULL),
	(472351403566115, 567254309459191, 286965799437461, 'member', 'active', NULL, '2026-12-07 13:43:30.407505+00', NULL, false, true, NULL, NULL, '2026-12-07 13:43:30.407505+00', '2026-12-07 13:43:30.407505+00', NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL),
	(752659771311241, 612529078498340, 286965799437461, 'member', 'active', NULL, '2026-12-07 13:43:30.409809+00', NULL, false, true, NULL, NULL, '2026-12-07 13:43:30.409809+00', '2026-12-07 13:43:30.409809+00', NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL),
	(520813452297419, 612529078498340, 889830505899109, 'admin', 'active', NULL, '2026-12-07 13:43:30.416+00', NULL, false, true, NULL, NULL, '2026-12-07 13:43:30.413337+00', '2026-12-07 13:43:30.413337+00', '2026-12-07 13:43:30.416+00', NULL, NULL, NULL, NULL, NULL, NULL, NULL),
	(165764257821833, 129839559312542, 889830505899109, 'member', 'active', NULL, '2026-12-07 13:43:30.431328+00', NULL, false, true, NULL, NULL, '2026-12-07 13:43:30.431328+00', '2026-12-07 13:43:30.431328+00', NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL),
	(835778407908577, 567254309459191, 624515960411171, 'admin', 'active', NULL, '2026-12-07 13:43:30.439+00', NULL, false, true, NULL, NULL, '2026-12-07 13:43:30.434853+00', '2026-12-07 13:43:30.434853+00', '2026-12-07 13:43:30.439+00', NULL, NULL, NULL, NULL, NULL, NULL, NULL),
	(242938831631519, 613384468505798, 624515960411171, 'member', 'active', NULL, '2026-12-07 13:43:30.447354+00', NULL, false, true, NULL, NULL, '2026-12-07 13:43:30.447354+00', '2026-12-07 13:43:30.447354+00', NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL);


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
	(688725428110431, 129839559312542, 1011, false, 567254309459191, 345021995418695, NULL, NULL, '{"group": "Løbeklubben Valby", "event_id": 288582671271047, "event_title": "Fælles løbetur rundt om Damhussøen", "display_name": "Mette Jensen"}', '2026-12-07 13:43:31.355+00', true, NULL, NULL),
	(182787366847736, 129839559312542, 1011, false, 612529078498340, 345021995418695, NULL, NULL, '{"group": "Løbeklubben Valby", "event_id": 288582671271047, "event_title": "Fælles løbetur rundt om Damhussøen", "display_name": "Søren Madsen"}', '2026-12-07 13:43:31.423+00', true, NULL, NULL),
	(343964242777282, 203295283606547, 1011, false, 567254309459191, 162936746574903, NULL, NULL, '{"group": "Strikkecafé i Aarhus", "event_id": 511220948182194, "event_title": "Strik og kaffe", "display_name": "Mette Jensen"}', '2026-12-07 13:43:31.511+00', true, NULL, NULL),
	(437152532149475, 203295283606547, 1011, false, 420347805988070, 162936746574903, NULL, NULL, '{"group": "Strikkecafé i Aarhus", "event_id": 511220948182194, "event_title": "Strik og kaffe", "display_name": "Karin Holm"}', '2026-12-07 13:43:31.543+00', true, NULL, NULL),
	(147077316256912, 567254309459191, 1016, false, 613384468505798, NULL, NULL, NULL, '{"gated": true, "excerpt": "", "is_group": false, "message_id": 184996621156000, "display_name": "Jens Nielsen", "conversation_id": 120572821906481, "participant_count": 2}', '2026-12-07 13:43:31.566+00', true, NULL, NULL),
	(644882648130805, 613384468505798, 1016, false, 567254309459191, NULL, NULL, NULL, '{"gated": false, "excerpt": "dm1.STkguLecQ5gQKJHF9JIIOR2ULZiSAttgs5mgMxo00VMjOd3LMRdX3J1tc924j5PbdEOHMEgb1rminVcUMhW9bEDAi-7Mtl7qBijlUKCHHbqs", "is_group": false, "message_id": 184996621160501, "display_name": "Mette Jensen", "conversation_id": 120572821906481, "participant_count": 2}', '2026-12-07 13:43:31.609+00', true, NULL, NULL),
	(458675878110422, 567254309459191, 1016, false, 613384468505798, NULL, NULL, NULL, '{"gated": false, "excerpt": "dm1.HzbsQSxzY0gfrVmMfM_o_qCpB_bkoghrj3hRLoO_9LtYO-7bGur5WyMODxYDS1saQZdGbHIhTBRfPybixZ4PTJ7CKyWdPg", "is_group": false, "message_id": 184996621162602, "display_name": "Jens Nielsen", "conversation_id": 120572821906481, "participant_count": 2}', '2026-12-07 13:43:31.629+00', true, NULL, NULL),
	(713219578102816, 567254309459191, 1016, false, 420347805988070, NULL, NULL, NULL, '{"gated": true, "excerpt": "", "is_group": true, "message_id": 184996621164803, "display_name": "Karin Holm", "conversation_id": 803339480614104, "participant_count": 3}', '2026-12-07 13:43:31.651+00', true, NULL, NULL),
	(246369283716182, 612529078498340, 1016, false, 420347805988070, NULL, NULL, NULL, '{"gated": true, "excerpt": "", "is_group": true, "message_id": 184996621164803, "display_name": "Karin Holm", "conversation_id": 803339480614104, "participant_count": 3}', '2026-12-07 13:43:31.651+00', true, NULL, NULL),
	(321604007949533, 420347805988070, 1016, false, 612529078498340, NULL, NULL, NULL, '{"gated": false, "excerpt": "dm1.JfGEMY5Gp5CTtJsPZqqr7qHc_H0lsOin0h4D8ac3KinvsGLu1zCS1-Zo8A", "is_group": true, "message_id": 184996621168804, "display_name": "Søren Madsen", "conversation_id": 803339480614104, "participant_count": 3}', '2026-12-07 13:43:31.692+00', true, NULL, NULL),
	(985296237532359, 567254309459191, 1016, false, 612529078498340, NULL, NULL, NULL, '{"gated": false, "excerpt": "dm1.8lCJSW_P0NMB22kdr1B0qiiTGTr0Vwd3oYEnDL6vqMC2-M1aBTQljtiQgw", "is_group": true, "message_id": 184996621168804, "display_name": "Søren Madsen", "conversation_id": 803339480614104, "participant_count": 3}', '2026-12-07 13:43:31.692+00', true, NULL, NULL),
	(275500985967822, 567254309459191, 1001, false, 613384468505798, 760154783278244, 759131633771557, 759131633771557, '{"group": "Haveklubben Østerbro", "excerpt": "Hej alle sammen! Foråret er på vej, og bedene trænger til en kærlig hånd. Vi mødes ved redskabsskur…", "reaction": "👍", "topic_title": "Arbejdsdag i haven", "display_name": "Jens Nielsen"}', '2026-12-07 10:43:30.504193+00', true, NULL, NULL),
	(170832372425930, 567254309459191, 1001, false, 203295283606547, 760154783278244, 759131633771557, 759131633771557, '{"group": "Haveklubben Østerbro", "excerpt": "Hej alle sammen! Foråret er på vej, og bedene trænger til en kærlig hånd. Vi mødes ved redskabsskur…", "reaction": "👍", "topic_title": "Arbejdsdag i haven", "display_name": "Anne Larsen"}', '2026-12-07 10:43:30.504193+00', true, NULL, NULL),
	(337670403290155, 567254309459191, 1001, false, 129839559312542, 760154783278244, 759131633771557, 759131633771557, '{"group": "Haveklubben Østerbro", "excerpt": "Hej alle sammen! Foråret er på vej, og bedene trænger til en kærlig hånd. Vi mødes ved redskabsskur…", "reaction": "❤️", "topic_title": "Arbejdsdag i haven", "display_name": "Ole Pedersen"}', '2026-12-07 10:43:30.504193+00', true, NULL, NULL),
	(896562650477750, 567254309459191, 1001, false, 612529078498340, 760154783278244, 759131633771557, 759131633771557, '{"group": "Haveklubben Østerbro", "excerpt": "Hej alle sammen! Foråret er på vej, og bedene trænger til en kærlig hånd. Vi mødes ved redskabsskur…", "reaction": "🌱", "topic_title": "Arbejdsdag i haven", "display_name": "Søren Madsen"}', '2026-12-07 10:43:30.504193+00', true, NULL, NULL),
	(376749367329837, 567254309459191, 1005, false, 613384468505798, 760154783278244, 759131633771557, 871049438704852, '{"group": "Haveklubben Østerbro", "excerpt": "Jeg tager gerne æbletræerne. Har nogen en ordentlig grensaks?", "topic_title": "Arbejdsdag i haven", "display_name": "Jens Nielsen", "is_reply_to_comment": false}', '2026-12-07 11:13:30.682627+00', true, NULL, NULL),
	(237260259259598, 613384468505798, 1001, false, 567254309459191, 760154783278244, 759131633771557, 871049438704852, '{"group": "Haveklubben Østerbro", "excerpt": "Jeg tager gerne æbletræerne. Har nogen en ordentlig grensaks?", "reaction": "👍", "topic_title": "Arbejdsdag i haven", "display_name": "Mette Jensen"}', '2026-12-07 11:13:30.682627+00', true, NULL, NULL),
	(439307546105033, 613384468505798, 1005, false, 129839559312542, 760154783278244, 759131633771557, 772955258295322, '{"group": "Haveklubben Østerbro", "excerpt": "Jeg har en, du kan låne. Den ligger i skuret.", "topic_title": "Arbejdsdag i haven", "display_name": "Ole Pedersen", "is_reply_to_comment": true}', '2026-12-07 11:43:30.737865+00', true, NULL, NULL),
	(597229614916676, 567254309459191, 1005, false, 203295283606547, 760154783278244, 759131633771557, 683266529911964, '{"group": "Haveklubben Østerbro", "excerpt": "Jeg kan desværre kun om søndagen, men så kommer jeg med kage 🍰", "topic_title": "Arbejdsdag i haven", "display_name": "Anne Larsen", "is_reply_to_comment": false}', '2026-12-07 12:43:30.771735+00', true, NULL, NULL),
	(544937764553885, 129839559312542, 1001, false, 612529078498340, 345021995418695, 134588541215961, 134588541215961, '{"group": "Løbeklubben Valby", "excerpt": "Godt løbet i morges, alle sammen! 7 km i regnvejr — I er seje. 💪", "reaction": "👍", "display_name": "Søren Madsen"}', '2026-12-07 01:43:31.108286+00', true, NULL, NULL),
	(665715735516383, 613384468505798, 1015, false, 203295283606547, 760154783278244, 759131633771557, 683266529911964, '{"group": "Haveklubben Østerbro", "excerpt": "Jeg kan desværre kun om søndagen, men så kommer jeg med kage 🍰", "topic_title": "Arbejdsdag i haven", "display_name": "Anne Larsen"}', '2026-12-07 12:43:30.771735+00', true, NULL, NULL),
	(828400400979139, 612529078498340, 1001, false, 567254309459191, 760154783278244, 771281458926617, 771281458926617, '{"group": "Haveklubben Østerbro", "excerpt": "Nogen der vil bytte squashplanter for tomatplanter? Jeg har sået alt for mange 😅", "reaction": "😂", "display_name": "Mette Jensen"}', '2026-12-06 17:43:30.794546+00', true, NULL, NULL),
	(250840178046169, 612529078498340, 1001, false, 203295283606547, 760154783278244, 771281458926617, 771281458926617, '{"group": "Haveklubben Østerbro", "excerpt": "Nogen der vil bytte squashplanter for tomatplanter? Jeg har sået alt for mange 😅", "reaction": "😂", "display_name": "Anne Larsen"}', '2026-12-06 17:43:30.794546+00', true, NULL, NULL),
	(570852168274979, 612529078498340, 1005, false, 567254309459191, 760154783278244, 771281458926617, 210459203851492, '{"group": "Haveklubben Østerbro", "excerpt": "Ja tak! Jeg har tre ekstra tomater af sorten Gardener''s Delight.", "display_name": "Mette Jensen", "is_reply_to_comment": false}', '2026-12-06 19:43:30.851071+00', true, NULL, NULL),
	(395581036454982, 567254309459191, 1004, false, 129839559312542, 760154783278244, 191121151915137, 191121151915137, '{"group": "Haveklubben Østerbro", "excerpt": "Vi gentager succesen fra sidste år med fællesspisning i haven. Alle tager en ret med, og vi sørger…", "topic_title": "Fællesspisningsarrangementet i juni", "display_name": "Ole Pedersen"}', '2026-12-04 15:43:30.877341+00', true, NULL, NULL),
	(879813658883261, 129839559312542, 1001, false, 567254309459191, 760154783278244, 191121151915137, 191121151915137, '{"group": "Haveklubben Østerbro", "excerpt": "Vi gentager succesen fra sidste år med fællesspisning i haven. Alle tager en ret med, og vi sørger…", "reaction": "🎉", "topic_title": "Fællesspisningsarrangementet i juni", "display_name": "Mette Jensen"}', '2026-12-04 15:43:30.877341+00', true, NULL, NULL),
	(119418777425069, 129839559312542, 1001, false, 613384468505798, 760154783278244, 191121151915137, 191121151915137, '{"group": "Haveklubben Østerbro", "excerpt": "Vi gentager succesen fra sidste år med fællesspisning i haven. Alle tager en ret med, og vi sørger…", "reaction": "🎉", "topic_title": "Fællesspisningsarrangementet i juni", "display_name": "Jens Nielsen"}', '2026-12-04 15:43:30.877341+00', true, NULL, NULL),
	(145210604987395, 129839559312542, 1001, false, 203295283606547, 760154783278244, 191121151915137, 191121151915137, '{"group": "Haveklubben Østerbro", "excerpt": "Vi gentager succesen fra sidste år med fællesspisning i haven. Alle tager en ret med, og vi sørger…", "reaction": "❤️", "topic_title": "Fællesspisningsarrangementet i juni", "display_name": "Anne Larsen"}', '2026-12-04 15:43:30.877341+00', true, NULL, NULL),
	(972525002355826, 567254309459191, 1005, false, 613384468505798, 624515960411171, 962338075129042, 696667530941492, '{"group": "Bestyrelsen", "excerpt": "Tak for referatet. Ingen rettelser herfra.", "topic_title": "Referat fra bestyrelsesmødet", "display_name": "Jens Nielsen", "is_reply_to_comment": false}', '2026-12-06 09:43:30.965289+00', true, NULL, NULL),
	(244731801523253, 203295283606547, 1001, false, 567254309459191, 162936746574903, 880488645940320, 880488645940320, '{"group": "Strikkecafé i Aarhus", "excerpt": "Se lige den hue, Karin strikkede færdig i går! Mønsteret hedder \"Bølgen\" og er gratis — jeg tager e…", "reaction": "😍", "display_name": "Mette Jensen"}', '2026-12-07 05:43:30.985426+00', true, NULL, NULL),
	(374781876962432, 203295283606547, 1001, false, 420347805988070, 162936746574903, 880488645940320, 880488645940320, '{"group": "Strikkecafé i Aarhus", "excerpt": "Se lige den hue, Karin strikkede færdig i går! Mønsteret hedder \"Bølgen\" og er gratis — jeg tager e…", "reaction": "❤️", "display_name": "Karin Holm"}', '2026-12-07 05:43:30.985426+00', true, NULL, NULL),
	(279176263267475, 203295283606547, 1005, false, 420347805988070, 162936746574903, 880488645940320, 181197512914104, '{"group": "Strikkecafé i Aarhus", "excerpt": "Tak! Den tog kun tre aftener 🧶", "display_name": "Karin Holm", "is_reply_to_comment": false}', '2026-12-07 06:43:31.034691+00', true, NULL, NULL),
	(838517528958057, 203295283606547, 1005, false, 567254309459191, 162936746574903, 880488645940320, 312390387307610, '{"group": "Strikkecafé i Aarhus", "excerpt": "Den er så fin. Jeg vil gerne have en kopi af mønsteret.", "display_name": "Mette Jensen", "is_reply_to_comment": false}', '2026-12-07 07:43:31.055299+00', true, NULL, NULL),
	(843761332331707, 420347805988070, 1015, false, 567254309459191, 162936746574903, 880488645940320, 312390387307610, '{"group": "Strikkecafé i Aarhus", "excerpt": "Den er så fin. Jeg vil gerne have en kopi af mønsteret.", "display_name": "Mette Jensen"}', '2026-12-07 07:43:31.055299+00', true, NULL, NULL),
	(767866080728300, 567254309459191, 1005, false, 203295283606547, 162936746574903, 278069302875200, 483170892518463, '{"group": "Strikkecafé i Aarhus", "excerpt": "Det viser jeg dig gerne på tirsdag. Tricket er at tage maskerne et halvt led inde.", "display_name": "Anne Larsen", "is_reply_to_comment": false}', '2026-12-05 13:43:31.093797+00', true, NULL, NULL),
	(159183998481563, 129839559312542, 1001, false, 567254309459191, 345021995418695, 134588541215961, 134588541215961, '{"group": "Løbeklubben Valby", "excerpt": "Godt løbet i morges, alle sammen! 7 km i regnvejr — I er seje. 💪", "reaction": "💪", "display_name": "Mette Jensen"}', '2026-12-07 01:43:31.108286+00', true, NULL, NULL),
	(354996545258556, 129839559312542, 1001, false, 613384468505798, 345021995418695, 134588541215961, 134588541215961, '{"group": "Løbeklubben Valby", "excerpt": "Godt løbet i morges, alle sammen! 7 km i regnvejr — I er seje. 💪", "reaction": "💪", "display_name": "Jens Nielsen"}', '2026-12-07 01:43:31.108286+00', true, NULL, NULL),
	(380511484626103, 129839559312542, 1005, false, 613384468505798, 345021995418695, 134588541215961, 933343712154698, '{"group": "Løbeklubben Valby", "excerpt": "Mine sko er stadig ikke tørre 😄", "display_name": "Jens Nielsen", "is_reply_to_comment": false}', '2026-12-07 02:43:31.155796+00', true, NULL, NULL),
	(751618559837244, 420347805988070, 1005, false, 567254309459191, 394905405064438, 247743608054827, 953736676865112, '{"group": "Planlægning af sommerfesten", "excerpt": "Jeg tager pynten og laver en playliste.", "topic_title": "Hvem tager sig af hvad?", "display_name": "Mette Jensen", "is_reply_to_comment": false}', '2026-12-05 22:43:31.185657+00', true, NULL, NULL),
	(789479261127687, 420347805988070, 1001, false, 612529078498340, 286965799437461, 678344682742843, 678344682742843, '{"group": "Digitale frivillige", "excerpt": "Husk: når et medlem ringer og ikke kan logge ind, så spørg først, om de har opdateret appen. Det lø…", "reaction": "👍", "display_name": "Søren Madsen"}', '2026-12-06 11:43:31.202606+00', true, NULL, NULL),
	(443254864381128, 420347805988070, 1001, false, 567254309459191, 286965799437461, 678344682742843, 678344682742843, '{"group": "Digitale frivillige", "excerpt": "Husk: når et medlem ringer og ikke kan logge ind, så spørg først, om de har opdateret appen. Det lø…", "reaction": "👍", "display_name": "Mette Jensen"}', '2026-12-06 11:43:31.202606+00', true, NULL, NULL),
	(471679601317029, 612529078498340, 1001, false, 129839559312542, 889830505899109, 200693808174109, 200693808174109, '{"group": "Fuglekiggere på Amager", "excerpt": "Vi så både rørhøg og skeheje på søndagens tur. Næste tur bliver i maj — følg med her.", "reaction": "🐦", "topic_title": "Tur til Kalvebod Fælled", "display_name": "Ole Pedersen"}', '2026-12-03 19:43:31.236988+00', true, NULL, NULL);


--
-- Data for Name: oidc_payloads; Type: TABLE DATA; Schema: public; Owner: -
--



--
-- Data for Name: pending_notification_emails; Type: TABLE DATA; Schema: public; Owner: -
--

INSERT INTO public.pending_notification_emails (id, user_id, notification_id, created_at) VALUES
	(1, 567254309459191, 147077316256912, '2026-12-07 13:43:31.547563+00'),
	(2, 613384468505798, 644882648130805, '2026-12-07 13:43:31.599136+00'),
	(3, 567254309459191, 458675878110422, '2026-12-07 13:43:31.620943+00'),
	(4, 567254309459191, 713219578102816, '2026-12-07 13:43:31.637911+00'),
	(5, 612529078498340, 246369283716182, '2026-12-07 13:43:31.637911+00'),
	(6, 420347805988070, 321604007949533, '2026-12-07 13:43:31.683089+00'),
	(7, 567254309459191, 985296237532359, '2026-12-07 13:43:31.683089+00');


--
-- Data for Name: personal_invite_links; Type: TABLE DATA; Schema: public; Owner: -
--



--
-- Data for Name: polls; Type: TABLE DATA; Schema: public; Owner: -
--

INSERT INTO public.polls (id, post_id, name, type, status, results, voters_visible, chart_type, min, max, close_at, created_at, updated_at) VALUES
	(327397305586786, 759131633771557, 'Hvilken dag passer dig?', 'regular', 'open', 'always', false, 'bar', NULL, NULL, NULL, '2026-12-07 13:43:30.466867+00', '2026-12-07 13:43:30.454074+00');


--
-- Data for Name: poll_options; Type: TABLE DATA; Schema: public; Owner: -
--

INSERT INTO public.poll_options (id, poll_id, digest, html, "position", created_at) VALUES
	(1, 327397305586786, '4c8ae05c5efabe4264f54a4087475bfb50be4dc9', 'Lørdag d. 12.', 0, '2026-12-07 13:43:30.454074+00'),
	(2, 327397305586786, '5b77af0ca7b4794564348aec51ddd53df6987e6d', 'Søndag d. 13.', 1, '2026-12-07 13:43:30.454074+00'),
	(3, 327397305586786, 'aba77cedf6acd33002980e333c5ee590da517fca', 'Lørdag d. 19.', 2, '2026-12-07 13:43:30.454074+00');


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
	(191121151915137, 567254309459191, '2026-12-07 13:43:30.855915+00');


--
-- Data for Name: post_mutes; Type: TABLE DATA; Schema: public; Owner: -
--



--
-- Data for Name: post_reads; Type: TABLE DATA; Schema: public; Owner: -
--

INSERT INTO public.post_reads (id, user_id, post_id, last_seen_at, created_at, updated_at) VALUES
	(1, 613384468505798, 759131633771557, '2026-12-07 13:43:30.645+00', '2026-12-07 13:43:30.64541+00', '2026-12-07 13:43:30.64541+00'),
	(2, 129839559312542, 759131633771557, '2026-12-07 13:43:30.704+00', '2026-12-07 13:43:30.704599+00', '2026-12-07 13:43:30.704599+00'),
	(3, 203295283606547, 759131633771557, '2026-12-07 13:43:30.74+00', '2026-12-07 13:43:30.740204+00', '2026-12-07 13:43:30.740204+00'),
	(4, 567254309459191, 771281458926617, '2026-12-07 13:43:30.823+00', '2026-12-07 13:43:30.823254+00', '2026-12-07 13:43:30.823254+00'),
	(5, 613384468505798, 962338075129042, '2026-12-07 13:43:30.936+00', '2026-12-07 13:43:30.936735+00', '2026-12-07 13:43:30.936735+00'),
	(6, 420347805988070, 880488645940320, '2026-12-07 13:43:31.013+00', '2026-12-07 13:43:31.013793+00', '2026-12-07 13:43:31.013793+00'),
	(7, 567254309459191, 880488645940320, '2026-12-07 13:43:31.037+00', '2026-12-07 13:43:31.03743+00', '2026-12-07 13:43:31.03743+00'),
	(8, 203295283606547, 278069302875200, '2026-12-07 13:43:31.078+00', '2026-12-07 13:43:31.078203+00', '2026-12-07 13:43:31.078203+00'),
	(9, 613384468505798, 134588541215961, '2026-12-07 13:43:31.141+00', '2026-12-07 13:43:31.14137+00', '2026-12-07 13:43:31.14137+00'),
	(10, 567254309459191, 247743608054827, '2026-12-07 13:43:31.172+00', '2026-12-07 13:43:31.172105+00', '2026-12-07 13:43:31.172105+00');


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
	(1, 759131633771557, 613384468505798, '👍', NULL, '2026-12-07 13:43:30.510001+00'),
	(2, 759131633771557, 203295283606547, '👍', NULL, '2026-12-07 13:43:30.555257+00'),
	(3, 759131633771557, 129839559312542, '❤️', NULL, '2026-12-07 13:43:30.591765+00'),
	(4, 759131633771557, 612529078498340, '🌱', NULL, '2026-12-07 13:43:30.626743+00'),
	(5, 871049438704852, 567254309459191, '👍', NULL, '2026-12-07 13:43:30.684831+00'),
	(6, 771281458926617, 567254309459191, '😂', NULL, '2026-12-07 13:43:30.796692+00'),
	(7, 771281458926617, 203295283606547, '😂', NULL, '2026-12-07 13:43:30.812425+00'),
	(8, 191121151915137, 567254309459191, '🎉', NULL, '2026-12-07 13:43:30.879675+00'),
	(9, 191121151915137, 613384468505798, '🎉', NULL, '2026-12-07 13:43:30.891404+00'),
	(10, 191121151915137, 203295283606547, '❤️', NULL, '2026-12-07 13:43:30.904285+00'),
	(11, 880488645940320, 567254309459191, '😍', NULL, '2026-12-07 13:43:30.988532+00'),
	(12, 880488645940320, 420347805988070, '❤️', NULL, '2026-12-07 13:43:31.000847+00'),
	(13, 134588541215961, 567254309459191, '💪', NULL, '2026-12-07 13:43:31.110364+00'),
	(14, 134588541215961, 613384468505798, '💪', NULL, '2026-12-07 13:43:31.121053+00'),
	(15, 134588541215961, 612529078498340, '👍', NULL, '2026-12-07 13:43:31.131045+00'),
	(16, 678344682742843, 612529078498340, '👍', NULL, '2026-12-07 13:43:31.204663+00'),
	(17, 678344682742843, 567254309459191, '👍', NULL, '2026-12-07 13:43:31.214375+00'),
	(18, 200693808174109, 129839559312542, '🐦', NULL, '2026-12-07 13:43:31.239101+00');


--
-- Data for Name: sessions; Type: TABLE DATA; Schema: public; Owner: -
--

INSERT INTO public.sessions (id, user_id, token_hash, user_agent, ip_address, last_seen_at, expires_at, revoked_at, created_at) VALUES
	(937208105784409, 567254309459191, 'k1.da13fadf867c7acb1c915ee48072adc3b249969d04910b49e3ea1862e66f51b1', 'replay / mette', NULL, NULL, '2099-01-01 00:00:00+00', NULL, '2026-12-07 13:43:31.846841+00'),
	(553106218439889, 129839559312542, 'k1.5ad33097601aae8b8dd6cd58558fc2fa77c50e1275411ad191dfdbb2f896b7e5', 'replay / ole', NULL, NULL, '2099-01-01 00:00:00+00', NULL, '2026-12-07 13:43:31.846841+00'),
	(638021067179126, 203295283606547, 'k1.1c6bd2b41fd88fba5785bc57a376c6b871ee6c9c825dfe6fcfd3202360ae074d', 'replay / anne', NULL, NULL, '2099-01-01 00:00:00+00', NULL, '2026-12-07 13:43:31.846841+00'),
	(673891958613217, 420347805988070, 'k1.a8829e68c75674d5a8d738f0ac388c7de396dc81c8234639e35d7c6009a7ebf9', 'replay / karin', NULL, NULL, '2099-01-01 00:00:00+00', NULL, '2026-12-07 13:43:31.846841+00'),
	(805277944091897, 613384468505798, 'k1.481e333e5288eb0415a4fa0e1af8a6940aa0cfa4c20884f524e5665e707bad73', 'replay / jens-revoked', NULL, NULL, '2099-01-01 00:00:00+00', '2026-12-01 00:00:00+00', '2026-12-07 13:43:31.846841+00'),
	(762915036435483, 612529078498340, 'k1.4548da22b5191b2524bfc9472f611a8f4a3810154062d4741d4efc03d1c51bf8', 'replay / soeren-expired', NULL, NULL, '2026-12-01 00:00:00+00', NULL, '2026-12-07 13:43:31.846841+00');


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
	(1, 613384468505798, '👍', NULL, 1, '2026-12-07 13:43:30.532+00'),
	(2, 203295283606547, '👍', NULL, 1, '2026-12-07 13:43:30.573+00'),
	(3, 129839559312542, '❤️', NULL, 1, '2026-12-07 13:43:30.608+00'),
	(4, 612529078498340, '🌱', NULL, 1, '2026-12-07 13:43:30.635+00'),
	(6, 567254309459191, '😂', NULL, 1, '2026-12-07 13:43:30.805+00'),
	(7, 203295283606547, '😂', NULL, 1, '2026-12-07 13:43:30.816+00'),
	(8, 567254309459191, '🎉', NULL, 1, '2026-12-07 13:43:30.883+00'),
	(9, 613384468505798, '🎉', NULL, 1, '2026-12-07 13:43:30.897+00'),
	(10, 203295283606547, '❤️', NULL, 1, '2026-12-07 13:43:30.908+00'),
	(11, 567254309459191, '😍', NULL, 1, '2026-12-07 13:43:30.993+00'),
	(12, 420347805988070, '❤️', NULL, 1, '2026-12-07 13:43:31.005+00'),
	(13, 567254309459191, '💪', NULL, 1, '2026-12-07 13:43:31.113+00'),
	(14, 613384468505798, '💪', NULL, 1, '2026-12-07 13:43:31.124+00'),
	(15, 612529078498340, '👍', NULL, 2, '2026-12-07 13:43:31.204663+00'),
	(5, 567254309459191, '👍', NULL, 2, '2026-12-07 13:43:31.214375+00'),
	(18, 129839559312542, '🐦', NULL, 1, '2026-12-07 13:43:31.242+00');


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

SELECT pg_catalog.setval('public.invites_id_seq', 1, false);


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


