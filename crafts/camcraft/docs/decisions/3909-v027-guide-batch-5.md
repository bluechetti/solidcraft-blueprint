## #3909 - v0.27 guide batch 5: machines pane, AI Chat, Fanuc/Doosan rotary zero, stock-band refusals, bull-nose envelope and 2D Offset links/arc entry

**What was decided.**
Batch 5 documents the next eight unticked items of #3909 (`#3797`, `#3798`, `#3799`, `#3801`, `#3805`, `#3808`, `#3818` and `#3823`) against current `upstream/main` (`7f229c29e`), with eight pinning tests in `site/tests/test_release_027_batch5.py`:

- `#3797` (`set-up/setups.md`, `## Machines`): documented the sticky assignment area outside both scroll areas, single-click inspection (`Selected: <name> - not yet this setup's machine`), **Use for this setup**, `Cannot assign:` reasons and one-undo-step double-click assignment (`test_3797_machines_pane_keeps_assignment_visible_and_assigns_on_double_click`).
- `#3798` (`automate/ai.md`, `automate/mcp.md`, `reference/troubleshooting.md`, `site/tests/test_guide_after_1995.py`): documented the exact environment status string (`Ready (key from environment; overrides the keychain)`), **Save key** / **Cancel key entry**, `Model changed. Click Test to test this model.`, **API key help** and **Ollama setup**, and removed stale `"no key entry form"` / `"no key-entry control in this panel yet"` text in `mcp.md` and `troubleshooting.md`, updating `test_guide_after_1995.py` in the same way `#3271` did (`test_3798_ai_chat_key_setup_readiness_and_help`).
- `#3799` (`automate/ai.md`): documented the current cloud defaults (`claude-sonnet-5-5`, `gpt-6.2-sol`, `gemini-4-hydrogen`), automatic Ollama tool-capable selection (`GET /api/tags`, `POST /api/show`, 5 s / 20 s limits, **Get Ollama models**, `automatic model` error prefix), and updated the pull example to `ollama pull ornith-1.5:35b` (`test_3799_ai_chat_ollama_tool_selection_and_cloud_defaults`).
- `#3801` (`check-and-post/posting.md`, `## Post processors`): documented Fanuc and Doosan DNM program-end rotary return to zero (`G49`, Z retract in G28/G53 mode, held rotary zero move, Doosan configured brake codes (`M11`/`M10` defaults only with `rotaryBrake` and no custom codes), incremental `G91 G28 X0 Y0`, trailing **Go home** handling) (`test_3801_fanuc_and_doosan_return_rotaries_to_zero_at_program_end`).
- `#3805` (`reference/refusals.md`, `reference/troubleshooting.md`, `operations/operations-2d.md`): documented the narrow stock-band refusal wording, rectangular `minimum side width` vs omitted curved width, document units and advice (`test_3805_narrow_stock_band_refusal_states_dimensions_and_advice`).
- `#3808` (`fundamentals/proving-out.md`, `reference/troubleshooting.md`): documented Envelope bull-nose straight upright gouge checking, fail-closed arc/tilted behavior and `bull-nose rest unmeasured from move <n>` (`rest_unjudged`, holds the post), while noting that milling Envelope operations still require ball-nose tools (`test_3808_envelope_verifier_checks_upright_bullnose_and_marks_rest_unmeasured`).
- `#3818` and `#3823` (`operations/operations-2d.md`, `## 2D Offset`): documented in-plane ring links, named lifts, and Arc entry in air reflecting current `main` (including `#3837`, `#3855`, `#3858`, `#3872` and `#3899` refinements) (`test_3818_offset_rings_stay_at_depth_and_name_each_lift`, `test_3823_offset_arc_entry_plunges_in_air_outside_stock`).

**Why.**
Every guide statement was verified against the live source on `upstream/main` (`7f229c29e`) rather than copying historical PR changelogs, so later shipped behavior (such as Outside Arc refusing instead of helix fallback from `#3899`, and `OpenAI (ChatGPT models)` / **Settings > AI** from `#3783` / `#4494`) is accurate.

**Considered and dropped.**
- Removing the `"Known issue in 0.26.0"` note in `operations-2d.md`: dropped for batch 5 because `#3748` (`#3872`) belongs to batch 6 and `site/tests/test_release_026_gaps.py` still pins that 0.26.0 release note.
- Leaving `"no key entry form"` in `automate/mcp.md` and `reference/troubleshooting.md`: dropped because `#3798` shipped the key entry form and those lines directly contradicted `automate/ai.md`.
- Editing the `#3909` checklist body before merge: dropped; items are ticked after merge, following batches 3 and 4.

**Cost to change later.**
Low. All changes are guide prose and site unittest pins.

**Review corrections for PR #5316.**
Use the declared Doosan brake codes and current clamp state in the guide. State that the bull-nose rest warning follows a completed upright geometry check. Describe lift notes as groups by reason and plane. Count Arc entry trials as the nominal radius plus four halvings. Separate model discovery exhaustion, total-budget expiry and model-list failure. These choices follow the current implementations. Dropped the unconditional brake codes and rest warning, one-note-per-lift wording, five-halving count and shared discovery error advice because they did not describe the shipped behavior. Existing site pins check these distinctions.
