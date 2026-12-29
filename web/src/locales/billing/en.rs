//! Cloud sign-up and billing in English.

use super::Billing;

pub const WORDS: Billing = Billing {
    title: "Start your cloud plan",
    lead: "First month free once. Cancel any time in the billing portal.",
    mode_label: "How will you use it?",
    mode_cloud: "Run my home for me",
    mode_cloud_hint: "Phones send straight to the cloud. No home computer needed.",
    mode_linked: "Keep a copy of my home",
    mode_linked_hint: "Link your own home computer to keep an off-home copy.",
    interval_label: "Billing",
    monthly: "Monthly — $3 / month (R$ 15 / 3 €)",
    yearly: "Yearly — $29 / year (R$ 149 / 29 €)",
    email_label: "Email",
    email_needed: "Enter your email address.",
    trial_note: "Stripe shows the exact price in your currency before you confirm.",
    go: "Continue to payment",
    opening: "Opening payment…",
    done_trial: "Thanks! Your free month has started.",
    done_paid: "Thanks! Your cloud plan is active.",
    done_detail: "Your login is on its way to your email. Check your inbox for your temporary password.",
    manage_billing: "Billing portal",
    manage_billing_hint: "Invoices, payment method, or cancel your plan",
};
