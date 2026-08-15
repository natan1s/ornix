export {
  formatDate,
  formatCurrency,
  formatNumber,
  formatFileSize,
  formatRelativeTime,
} from './format.js';

export {
  isValidEmail,
  isNotEmpty,
  isValidUrl,
  isWithinRange,
} from './validation.js';

export {
  PlatformContext,
  usePlatform,
  createPlatformContext,
  webPlatform,
  type PlatformCapabilities,
  type PlatformContextValue,
  type PlatformProvider,
  type DeviceInfo,
} from './platform.js';
