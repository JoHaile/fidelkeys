import { z } from "zod";

export const contactSchema = z.object({
  name: z.string().trim().min(2, "Please enter your name.").max(100, "Name is too long."),
  email: z.email("Please enter a valid email address.").max(254, "Email is too long."),
  subject: z.string().trim().min(3, "Please add a short subject.").max(150, "Subject is too long."),
  message: z
    .string()
    .trim()
    .min(10, "Please write at least 10 characters.")
    .max(4000, "Message is too long (4000 characters max)."),
});

export type ContactInput = z.infer<typeof contactSchema>;

export const signupSchema = z.object({
  secret: z.string().min(1, "Enter the signup phrase."),
  name: z.string().trim().min(2, "Enter your name.").max(100, "Name is too long."),
  email: z.email("Enter a valid email address.").max(254, "Email is too long."),
  password: z
    .string()
    .min(10, "Use at least 10 characters.")
    .max(128, "Password is too long."),
});

/** First validation error message, for compact form feedback. */
export function firstIssue(error: z.ZodError): string {
  return error.issues[0]?.message ?? "Please check the form and try again.";
}
