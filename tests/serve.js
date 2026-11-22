// 本地静态服务，仅用于新窗口行为的自动化验证：node tests/serve.js
const http = require('http');
const fs = require('fs');
const path = require('path');

const root = __dirname;
const port = 8765;

http
  .createServer((req, res) => {
    const rel = decodeURIComponent(req.url.split('?')[0]);
    const file = rel === '/' ? path.join(root, 'popup-test.html') : path.join(root, rel);
    if (!file.startsWith(root)) {
      res.writeHead(403);
        return res.end('forbidden');
    }
    fs.readFile(file, (err, data) => {
      if (err) {
        res.writeHead(404);
        return res.end('not found');
      }
      const isHtml = file.endsWith('.html');
      res.writeHead(200, { 'Content-Type': isHtml ? 'text/html; charset=utf-8' : 'application/octet-stream' });
      res.end(data);
    });
  })
  .listen(port, '127.0.0.1', () => console.log(`test server: http://127.0.0.1:${port}/popup-test.html`));
