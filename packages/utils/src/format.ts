/**
 * Formatting utilities for the Ornix platform.
 */

/** Standard date format options. */
type DateFormatPreset = 'short' | 'medium' | 'long' | 'full' | 'iso';

/**
 * Format a date string or Date object into a human-readable format.
 *
 * @param date - The date to format (ISO string, timestamp, or Date object).
 * @param preset - The format preset to use (default: 'medium').
 * @param locale - The BCP 47 locale string (default: 'en-US').
 */
export function formatDate(
  date: string | Date | number,
  preset: DateFormatPreset = 'medium',
  locale = 'en-US',
): string {
  const dateObj = typeof date === 'string' || typeof date === 'number'
    ? new Date(date)
    : date;

  if (isNaN(dateObj.getTime())) {
    return 'Invalid date';
  }

  if (preset === 'iso') {
    return dateObj.toISOString();
  }

  const optionsMap: Record<DateFormatPreset, Intl.DateTimeFormatOptions> = {
    short: { month: 'numeric', day: 'numeric', year: '2-digit' },
    medium: { month: 'short', day: 'numeric', year: 'numeric' },
    long: { month: 'long', day: 'numeric', year: 'numeric' },
    full: { weekday: 'long', month: 'long', day: 'numeric', year: 'numeric' },
    iso: {},
  };

  const options = optionsMap[preset];

  return new Intl.DateTimeFormat(locale, options).format(dateObj);
}

/**
 * Format a number as a currency string.
 *
 * @param amount - The numeric amount.
 * @param currency - The ISO 4217 currency code (default: 'USD').
 * @param locale - The BCP 47 locale string (default: 'en-US').
 */
export function formatCurrency(
  amount: number,
  currency = 'USD',
  locale = 'en-US',
): string {
  return new Intl.NumberFormat(locale, {
    style: 'currency',
    currency,
    minimumFractionDigits: 2,
    maximumFractionDigits: 2,
  }).format(amount);
}

/**
 * Format a number with locale-aware grouping and decimal separators.
 *
 * @param value - The number to format.
 * @param options - Intl.NumberFormat options (e.g. minimumFractionDigits).
 * @param locale - The BCP 47 locale string (default: 'en-US').
 */
export function formatNumber(
  value: number,
  options?: Intl.NumberFormatOptions,
  locale = 'en-US',
): string {
  return new Intl.NumberFormat(locale, options).format(value);
}

/**
 * Format a byte count into a human-readable file size string.
 *
 * @param bytes - The number of bytes.
 * @param decimals - Number of decimal places (default: 2).
 */
export function formatFileSize(bytes: number, decimals = 2): string {
  if (bytes === 0) return '0 Bytes';

  const k = 1024;
  const sizes = ['Bytes', 'KB', 'MB', 'GB', 'TB', 'PB'];
  const i = Math.floor(Math.log(bytes) / Math.log(k));

  const value = bytes / Math.pow(k, i);
  return `${value.toFixed(decimals)} ${sizes[i]}`;
}

/**
 * Format a date as a relative time string (e.g. "3 minutes ago", "in 2 days").
 *
 * @param date - The date to format relative to now.
 * @param locale - The BCP 47 locale string (default: 'en-US').
 */
export function formatRelativeTime(
  date: string | Date | number,
  locale = 'en-US',
): string {
  const dateObj = typeof date === 'string' || typeof date === 'number'
    ? new Date(date)
    : date;

  const now = Date.now();
  const diffMs = dateObj.getTime() - now;
  const diffSeconds = Math.round(diffMs / 1000);

  // Use the Intl.RelativeTimeFormat API
  const rtf = new Intl.RelativeTimeFormat(locale, { numeric: 'auto' });

  const units: [number, Intl.RelativeTimeFormatUnit][] = [
    [60, 'second'],
    [60, 'minute'],
    [24, 'hour'],
    [30, 'day'],
    [12, 'month'],
    [Infinity, 'year'],
  ];

  let remaining = Math.abs(diffSeconds);
  let unit: Intl.RelativeTimeFormatUnit = 'second';

  for (const [threshold, u] of units) {
    if (remaining < threshold) {
      unit = u;
      break;
    }
    remaining = Math.floor(remaining / threshold);
  }

  return rtf.format(Math.sign(diffSeconds) * -remaining, unit);
}
