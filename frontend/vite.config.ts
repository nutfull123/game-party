import {defineConfig} from 'vite';
import react from '@vitejs/plugin-react';
export default defineConfig({base:'./',plugins:[react()],server:{proxy:{'/api/room':{target:'https://wong-kham-party.ochreigloo16.chatgpt.site',changeOrigin:true}}},build:{outDir:'../docs',emptyOutDir:true}});
