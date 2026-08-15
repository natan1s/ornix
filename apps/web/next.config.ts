import type { NextConfig } from "next";

const nextConfig: NextConfig = {
  transpilePackages: [
    "@ornix/ui",
    "@ornix/api-client",
    "@ornix/schemas",
    "@ornix/auth",
    "@ornix/config",
    "@ornix/utils",
  ],
};

export default nextConfig;
