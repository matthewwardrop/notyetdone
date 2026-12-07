// Single source of truth for built-in sidebar view filter queries.
// Both the main task view and the sidebar nav-count badges use these exact queries
// evaluated by the backend/SDK filter engine.
export const BUILT_IN_VIEW_FILTERS = {
  inbox: '!project',
  today: 'due before: tomorrow | started:today | deadline before: tomorrow',
  upcoming:
    '(due after: yesterday & due before: +7 days) | (deadline after: yesterday & deadline before: +7 days)',
};

export function queryMentionsCompleted(query) {
  if (!query) return false;
  return /\b(complete|completed|status\s*:\s*done)\b/i.test(query);
}

export function getEffectiveTzOffsetMinutes(overrideVal) {
  if (overrideVal && overrideVal !== 'auto') {
    const parsed = Number(overrideVal);
    if (!Number.isNaN(parsed)) return parsed;
  }
  return -(new Date().getTimezoneOffset());
}
