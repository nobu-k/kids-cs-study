/** Estimates how long a program takes for a large input, from the times for small ones. */

export interface Point {
  size: number;
  milliseconds: number;
}

export interface Forecast {
  milliseconds: number;
  /** Whether each additional element multiplies the time, as for O(2ⁿ). */
  isExponential: boolean;
}

/** Larger sizes cannot come from a program whose time grows exponentially. */
const MAX_EXPONENTIAL_SIZE = 200;
/** Hardly any program takes O(n⁶), so times that grow like that are exponential, even if they are inexact. */
const MAX_EXPONENT = 5;
/** The factor if each element needs the results for the two before it, as in the Fibonacci numbers. */
const GOLDEN_RATIO = (1 + Math.sqrt(5)) / 2;
/** What each additional element usually multiplies an exponential time by: this, two choices, three, or one more digit. */
const COMMON_FACTORS = [GOLDEN_RATIO, 2, 3, 10];
/** Shorter times are too inexact to see how they grow. */
const MIN_MILLISECONDS = 0.05;

const SECOND = 1000;
const MINUTE = 60 * SECOND;
const HOUR = 60 * MINUTE;
const DAY = 24 * HOUR;
const YEAR = 365.25 * DAY;
const AGE_OF_THE_UNIVERSE = 1.4e10 * YEAR;

interface Line {
  slope: number;
  error: number;
}

/** The line closest to the points (xs, ys). The later points count more, because they were measured more exactly. */
function fitLine(xs: number[], ys: number[]): Line {
  const weights = xs.map((_, index) => index + 1);
  const total = weights.reduce((sum, weight) => sum + weight, 0);
  const mean = (values: number[]): number => values.reduce((sum, value, i) => sum + value * (weights[i] as number), 0) / total;
  const [meanX, meanY] = [mean(xs), mean(ys)];
  const covariance = mean(xs.map((x, i) => (x - meanX) * ((ys[i] as number) - meanY)));
  const slope = covariance / mean(xs.map((x) => (x - meanX) ** 2));
  const error = mean(xs.map((x, i) => (meanY + slope * (x - meanX) - (ys[i] as number)) ** 2));
  return { slope, error };
}

function logFactorial(n: number): number {
  let sum = 0;
  for (let i = 2; i <= n; i += 1) {
    sum += Math.log(i);
  }
  return sum;
}

/** Returns an estimate for `size`, or null if there are too few measurements. */
export function forecast(points: readonly Point[], size: number): Forecast | null {
  const exact = points.filter((point) => point.milliseconds >= MIN_MILLISECONDS);
  const last = points[points.length - 1];
  if (last === undefined || points.length < 2) {
    return null;
  }
  if (exact.length < 2) {
    // Even the largest input takes no time that can be measured.
    return { milliseconds: last.milliseconds, isExponential: false };
  }
  const times = exact.map((point) => Math.log(point.milliseconds));
  /** Continues the line through the points. `transform` is what turns the growth into a line. */
  const extend = (slope: number, transform: (size: number) => number): number => {
    const largest = exact[exact.length - 1] as Point;
    return largest.milliseconds * Math.exp(Math.max(slope, 0) * (transform(size) - transform(largest.size)));
  };

  const power = fitLine(exact.map((point) => Math.log(point.size)), times);
  const sizes = exact.map((point) => point.size);
  if (Math.max(...sizes) <= MAX_EXPONENTIAL_SIZE) {
    const exponential = fitLine(sizes, times);
    const isExponential = power.slope > MAX_EXPONENT || (sizes.length > 2 && exponential.error < power.error);
    if (isExponential && exponential.slope > 0) {
      const factorial = fitLine(sizes.map(logFactorial), times);
      // Comparing the errors would not be reliable. But the slope is 1 for O(n!), and far from it for O(2ⁿ) and one more digit.
      if (factorial.slope > 0.75 && factorial.slope < 1.12) {
        return { milliseconds: extend(factorial.slope, logFactorial), isExponential };
      }
      // Small errors of the factor would grow with every element.
      const factor = Math.exp(exponential.slope);
      const distance = (known: number): number => Math.abs(factor / known - 1);
      const nearest = COMMON_FACTORS.reduce((best, known) => (distance(known) < distance(best) ? known : best));
      const slope = distance(nearest) < 0.15 ? Math.log(nearest) : exponential.slope;
      return { milliseconds: extend(slope, (n) => n), isExponential };
    }
  }
  // O(n), O(n²) and so on. The measured times are never exact.
  const rounded = Math.round(power.slope);
  const exponent = Math.abs(power.slope - rounded) < 0.35 ? rounded : power.slope;
  return { milliseconds: extend(exponent, Math.log), isExponential: false };
}

/** A number with two digits that count, e.g. 29,000. */
function roughly(value: number): string {
  return Number(value.toPrecision(2)).toLocaleString("en-US");
}

/** A time in words, e.g. "12 ms" or "29,000 years". */
export function describeTime(milliseconds: number): string {
  const years = milliseconds / YEAR;
  if (milliseconds < 1) {
    return "less than 1 ms";
  }
  if (milliseconds < SECOND) {
    return Math.round(milliseconds) + " ms";
  }
  if (milliseconds < 100 * SECOND) {
    const seconds = milliseconds / SECOND;
    return (seconds < 10 ? seconds.toFixed(1) : Math.round(seconds)) + " s";
  }
  if (milliseconds < 100 * MINUTE) {
    return Math.round(milliseconds / MINUTE) + " minutes";
  }
  if (milliseconds < 2 * DAY) {
    return Math.round(milliseconds / HOUR) + " hours";
  }
  if (years < 2) {
    return Math.round(milliseconds / DAY) + " days";
  }
  if (years < 1e6) {
    return roughly(years) + " years";
  }
  if (years < 1e9) {
    return roughly(years / 1e6) + " million years";
  }
  if (years < 1e12) {
    return roughly(years / 1e9) + " billion years";
  }
  const digits = [...String(Math.floor(Math.log10(years)))].map((digit) => "⁰¹²³⁴⁵⁶⁷⁸⁹"[Number(digit)]);
  return "10" + digits.join("") + " years";
}

/** Whether a time is so long that it needs a comparison. */
export function isLongerThanTheUniverse(milliseconds: number): boolean {
  return milliseconds > AGE_OF_THE_UNIVERSE;
}
