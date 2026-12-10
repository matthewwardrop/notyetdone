const MONTH_ABBR = [
  '',
  'Jan',
  'Feb',
  'Mar',
  'Apr',
  'May',
  'Jun',
  'Jul',
  'Aug',
  'Sep',
  'Oct',
  'Nov',
  'Dec',
];

const WEEKDAY_NAMES = {
  Mon: 'Monday',
  Tue: 'Tuesday',
  Wed: 'Wednesday',
  Thu: 'Thursday',
  Fri: 'Friday',
  Sat: 'Saturday',
  Sun: 'Sunday',
};

function ordinalSuffix(n) {
  if (n >= 11 && n <= 13) return 'th';
  switch (n % 10) {
    case 1:
      return 'st';
    case 2:
      return 'nd';
    case 3:
      return 'rd';
    default:
      return 'th';
  }
}

export function formatRecurrenceRule(rule) {
  if (!rule || typeof rule !== 'object' || !rule.type) return '';

  const prefix = rule.is_relative ? 'every!' : 'every';
  const interval = Math.max(1, Number(rule.interval) || 1);
  let base = '';

  switch (rule.type) {
    case 'daily':
      base = interval === 1 ? `${prefix} day` : `${prefix} ${interval} days`;
      break;
    case 'weekdays':
      base = `${prefix} weekday`;
      break;
    case 'weekends':
      base = `${prefix} weekend`;
      break;
    case 'weekly': {
      const days = Array.isArray(rule.days_of_week) ? rule.days_of_week : [];
      if (days.length === 0) {
        base = interval === 1 ? `${prefix} week` : `${prefix} ${interval} weeks`;
      } else if (interval === 1) {
        base = `${prefix} ${days.join(', ')}`;
      } else {
        base = `${prefix} ${interval} weeks on ${days.join(', ')}`;
      }
      break;
    }
    case 'monthly':
      base = interval === 1 ? `${prefix} month` : `${prefix} ${interval} months`;
      break;
    case 'monthly_day': {
      const day = Math.min(31, Math.max(1, Number(rule.day) || 1));
      const dStr = `${day}${ordinalSuffix(day)}`;
      base =
        interval === 1
          ? `${prefix} month on the ${dStr}`
          : `${prefix} ${interval} months on the ${dStr}`;
      break;
    }
    case 'monthly_last_day':
      base =
        interval === 1
          ? `${prefix} month on the last day`
          : `${prefix} ${interval} months on the last day`;
      break;
    case 'monthly_nth_weekday': {
      const nthStr =
        rule.nth === -1 ? 'last' : `${rule.nth}${ordinalSuffix(Number(rule.nth) || 1)}`;
      const wdName = WEEKDAY_NAMES[rule.weekday] || rule.weekday || 'Monday';
      base =
        interval === 1
          ? `${prefix} ${nthStr} ${wdName}`
          : `${prefix} ${interval} months on the ${nthStr} ${wdName}`;
      break;
    }
    case 'yearly':
      base = interval === 1 ? `${prefix} year` : `${prefix} ${interval} years`;
      break;
    case 'yearly_month_day': {
      const m = MONTH_ABBR[Number(rule.month)] || 'Jan';
      const day = Math.min(31, Math.max(1, Number(rule.day) || 1));
      const dStr = `${day}${ordinalSuffix(day)}`;
      base =
        interval === 1
          ? `${prefix} ${dStr} ${m}`
          : `${prefix} ${interval} years on ${dStr} ${m}`;
      break;
    }
    default:
      base = 'Recurring';
  }

  if (rule.until) {
    return `${base} until ${rule.until}`;
  }
  return base;
}
