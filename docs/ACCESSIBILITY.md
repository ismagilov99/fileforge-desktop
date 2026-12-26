# Accessibility verification

The interface uses semantic landmarks, native labels, tab/tabpanel roles, Arrow/Home/End keyboard navigation, visible focus styles, polite live status regions, named progress ranges, descriptive remove/reorder labels, a skip link, touch-sized controls, reduced-motion handling and forced-colors overrides. The three themes have an automated source-token contrast gate that checks normal-text colors against all four theme surfaces and foreground text on accent surfaces at a WCAG AA 4.5:1 minimum.

`e2e/accessibility.spec.ts` runs axe-core against the initial view and all five panels, validates tab/tabpanel relationships, keyboard traversal, theme persistence, skip-link behavior and explicit progressbar ranges. `e2e/fileforge.spec.ts` checks narrow viewports at 320, 360, 375 and 440 CSS pixels. These automated checks are a regression baseline, not an accessibility certification; actual browser/assistive-technology testing remains required.

## Manual release checklist

- Complete every workflow using keyboard only; confirm there are no keyboard traps.
- Check focus order and focus restoration after tab changes, errors, cancellation and asynchronous completion.
- Confirm screen-reader announcement of operation status, progress, validation messages and download fallback links using NVDA/VoiceOver/TalkBack where available.
- Check 200% browser zoom and 320 CSS-pixel viewport width without loss of functionality.
- Verify light and dark contrast with rendered colors, not only source tokens; verify the Warm Sand palette in packaged WebView as well as browser.
- Verify forced-colors/high-contrast mode and `prefers-reduced-motion`.
- Check that every input has a programmatic label and errors are associated with the relevant control.
- Review axe findings; document any accepted exception and rationale rather than silently disabling a rule.
- Perform a physical keyboard and screen-reader pass on a supported Windows build before release acceptance.

## Standards references and scope boundaries

- [WCAG 2.2 — Understanding Success Criterion 1.4.3, Contrast (Minimum)](https://www.w3.org/WAI/WCAG22/Understanding/contrast-minimum): 4.5:1 for normal text and 3:1 for large text. FileForge's source-token gate applies 4.5:1 to every token pair it checks, including tokens that may render large, as a conservative rule.
- [WCAG 2.2 — Understanding Success Criterion 2.4.7, Focus Visible](https://www.w3.org/WAI/WCAG22/Understanding/focus-visible): keyboard focus needs a visible indicator. The source includes `:focus-visible` and a forced-colors system outline, but visual behavior still needs browser/Windows testing.
- [WAI-ARIA Authoring Practices — Tabs Pattern](https://www.w3.org/WAI/ARIA/apg/patterns/tabs/): reference for tab/tabpanel relationships and Arrow/Home/End keyboard behavior covered by the authored E2E tests.
- [MDN — `forced-colors`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/At-rules/%40media/forced-colors): forced-colors mode and system palette behavior; the Windows High Contrast acceptance check remains NOT RUN.
- [MDN — `prefers-reduced-motion`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/At-rules/%40media/prefers-reduced-motion): user preference to reduce non-essential movement; the authored browser test remains NOT RUN.

The 102-pair contrast check does not inspect rendered gradients, images, opacity compositing, focus-indicator contrast, non-text controls, 200% zoom/reflow, browser zoom, actual forced-colors output, or screen-reader announcements. Those checks remain in the manual/release acceptance list and must not be inferred from this source-level result.
