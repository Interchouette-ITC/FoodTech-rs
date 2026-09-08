/** Dev proxy: browser `/api/*` → FoodTech-rs API. */
function apiTarget() {
  const fromProxy = process.env.FOODTECH_API_PROXY;
  if (fromProxy) {
    return fromProxy.replace(/\/$/, '');
  }
  const bind = process.env.FOODTECH_BIND || '127.0.0.1:8080';
  if (bind.startsWith('http://') || bind.startsWith('https://')) {
    return bind.replace(/\/$/, '');
  }
  return `http://${bind}`;
}

module.exports = {
  '/api': {
    target: apiTarget(),
    secure: false,
    changeOrigin: true,
    pathRewrite: { '^/api': '' },
    logLevel: 'warn',
  },
  '/uploads': {
    target: apiTarget(),
    secure: false,
    changeOrigin: true,
    logLevel: 'warn',
  },
};
