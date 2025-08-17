#!/usr/bin/bash

rm -rf dist/
rm -rf target/dx/aachen-site/release/web/public/
cd aachen-site/
npx tailwindcss -i ./input.css -o ./assets/tailwind.css --minify
dx build --platform web --release
cd ..
mv target/dx/aachen-site/release/web/public/ dist/
sed -i '/<\/title>/a <link href="https://static.igem.wiki/teams/5088/wiki/images/logo.svg" rel="icon" type="image/svg+xml">' dist/index.html
echo '/* /index.html 200' > dist/_redirects
