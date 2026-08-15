/**
 * Validation utilities for the Ornix platform.
 * Pure functions that return boolean results — no throwing.
 */

/**
 * Check if a string is a valid email address.
 * Uses a practical RFC 5322-ish pattern (not exhaustive, but covers real-world cases).
 */
export function isValidEmail(email: string): boolean {
  if (!email || typeof email !== 'string') return false;

  const emailRegex = /^[^\s@]+@[^\s@]+\.[^\s@]+$/;
  return emailRegex.test(email.trim());
}

/**
 * Check if a value is not empty.
 * Works for strings, arrays, and objects.
 * - Strings: non-whitespace content
 * - Arrays: at least one element
 * - Objects: at least one own property
 * - Null/undefined: always false
 */
export function isNotEmpty(value: unknown): boolean {
  if (value === null || value === undefined) return false;

  if (typeof value === 'string') {
    return value.trim().length > 0;
  }

  if (Array.isArray(value)) {
    return value.length > 0;
  }

  if (typeof value === 'object') {
    return Object.keys(value).length > 0;
  }

  return true;
}

/**
 * Check if a string is a valid URL.
 * Validates that the URL has a supported protocol and a valid hostname.
 */
export function isValidUrl(url: string, protocols?: string[]): boolean {
  if (!url || typeof url !== 'string') return false;

  const allowedProtocols = protocols ?? ['http:', 'https:'];

  try {
    const parsed = new URL(url);
    return allowedProtocols.includes(parsed.protocol);
  } catch {
    return false;
  }
}

/**
 * Check if a numeric value is within a given range (inclusive).
 *
 * @param value - The value to check.
 * @param min - The minimum allowed value.
 * @param max - The maximum allowed value.
 */
export function isWithinRange(value: number, min: number, max: number): boolean {
  if (typeof value !== 'number' || isNaN(value)) return false;
  return value >= min && value <= max;
}
