import { neon } from "@neondatabase/serverless";
import { drizzle } from "drizzle-orm/neon-http";
import * as schema from "./schema";

// The Neon HTTP client connects lazily, so a placeholder keeps `next build`
// (and `next dev` before .env.local exists) working. Any real query without
// DATABASE_URL fails loudly at request time instead.
const connectionString =
  process.env.DATABASE_URL ?? "postgresql://placeholder:placeholder@localhost:5432/fidelkeys";

export const db = drizzle(neon(connectionString), { schema });
