//! Cloud sign-up and billing in Spanish.

use super::Billing;

pub const WORDS: Billing = Billing {
    title: "Empieza tu plan en la nube",
    lead: "Primer mes gratis una sola vez. Cancela cuando quieras en el portal de facturación.",
    mode_label: "¿Cómo lo vas a usar?",
    mode_cloud: "Administra mi hogar por mí",
    mode_cloud_hint: "Los teléfonos envían directo a la nube. Sin computadora en casa.",
    mode_linked: "Guarda una copia de mi hogar",
    mode_linked_hint: "Vincula la computadora de tu hogar para guardar una copia fuera de casa.",
    interval_label: "Facturación",
    monthly: "Mensual — US$ 3 / mes (R$ 15 / 3 €)",
    yearly: "Anual — US$ 29 / año (R$ 149 / 29 €)",
    email_label: "Correo electrónico",
    email_needed: "Ingresa tu dirección de correo.",
    trial_note: "Stripe muestra el precio exacto en tu moneda antes de confirmar.",
    go: "Continuar al pago",
    opening: "Abriendo pago…",
    done_trial: "¡Gracias! Tu mes gratis ya empezó.",
    done_paid: "¡Gracias! Tu plan en la nube está activo.",
    done_detail: "Tu acceso va en camino a tu correo. Revisa tu bandeja de entrada para ver tu contraseña temporal.",
    manage_billing: "Portal de facturación",
    manage_billing_hint: "Facturas, método de pago o cancelar tu plan",
};
