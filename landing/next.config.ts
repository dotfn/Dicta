import path from "node:path";
import type { NextConfig } from "next";

const nextConfig: NextConfig = {
  images: {
    unoptimized: true,
  },
  transpilePackages: ["runonweb"],
  outputFileTracingRoot: path.join(__dirname),
  webpack: (config, { isServer }) => {
    if (isServer) {
      config.resolve.alias = {
        ...config.resolve.alias,
        "runonweb/stt": false,
        "runonweb/core": false,
        "@huggingface/transformers": false,
        "onnxruntime-node": false,
        sharp: false,
      };
    } else {
      config.resolve.alias = {
        ...config.resolve.alias,
        "onnxruntime-node": false,
        sharp: false,
      };
    }
    return config;
  },
};

export default nextConfig;
