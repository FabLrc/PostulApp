/** @type {import('next').NextConfig} */
const nextConfig = {
  output: "standalone",
  images: {
    domains: ["cdn.discordapp.com"],
  },
};

export default nextConfig;
