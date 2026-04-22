# ─── Stage 1: Build Angular ───
FROM node:20-alpine AS builder

WORKDIR /app

COPY package*.json ./
RUN npm ci

COPY . .
RUN npm run build -- --configuration=production

# ─── Stage 2: Serve with Nginx ───
FROM nginx:alpine

# Kopiraj custom nginx config
COPY nginx.conf /etc/nginx/conf.d/default.conf

# Kopiraj build output
COPY --from=builder /app/dist/rent-manager/browser /usr/share/nginx/html

EXPOSE 80

CMD ["nginx", "-g", "daemon off;"]
