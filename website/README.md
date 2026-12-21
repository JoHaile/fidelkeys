# FidelKeys website

Next.js landing page, contact form, and hidden better-auth admin inbox for FidelKeys.

## Local setup

1. Use Node.js 24.
2. Copy `.env.example` to `.env.local`.
3. Fill `DATABASE_URL`, `BETTER_AUTH_SECRET`, `BETTER_AUTH_URL`, and `ADMIN_SIGNUP_SECRET`.
4. Run `npm install`.
5. Run `npm run db:push` once to create or update the database tables.
6. Run `npm run dev`, open `http://localhost:3000`, and use `/admin/signup` with the signup secret once.

## Deploy on Vercel

1. Import this repository in Vercel.
2. Set **Root Directory** to `website`.
3. Add `DATABASE_URL`, `BETTER_AUTH_SECRET`, `BETTER_AUTH_URL`, and `ADMIN_SIGNUP_SECRET` in Production, Preview and Development environments.
4. Set `BETTER_AUTH_URL` to the Vercel production URL (and set `NEXT_PUBLIC_SITE_URL` if you use a custom domain).
5. Deploy. If a custom domain is used, also set it in `BETTER_AUTH_TRUSTED_ORIGINS`, comma-separated if needed.

## Security notes

- The contact form is validated server-side and uses a honeypot plus a per-IP hash limit.
- The admin area is not linked or indexed and server actions re-check the session.
- Public signup is disabled; `/admin/signup` requires `ADMIN_SIGNUP_SECRET`.
- Secrets and raw IP addresses are never returned to the browser or committed to git.
- Database tables are managed with Drizzle; `npm run db:push` applies the current schema.
