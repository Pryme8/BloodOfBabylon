"""python web/serve.py [port]: serves this folder to this computer only, and never lets the browser keep an old copy."""
import sys,os,http.server
class H(http.server.SimpleHTTPRequestHandler):
    extensions_map={**http.server.SimpleHTTPRequestHandler.extensions_map,'.wasm':'application/wasm','.js':'text/javascript'}
    def end_headers(s): s.send_header('Cache-Control','no-store');super().end_headers()
    def log_message(s,*a): pass
os.chdir(os.path.dirname(os.path.dirname(os.path.abspath(__file__))));http.server.ThreadingHTTPServer(('127.0.0.1',int(sys.argv[1]) if len(sys.argv)>1 else 8791),H).serve_forever()
