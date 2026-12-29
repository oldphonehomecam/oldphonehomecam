//! Cloud sign-up and billing in Portuguese.

use super::Billing;

pub const WORDS: Billing = Billing {
    title: "Comece seu plano na nuvem",
    lead: "Primeiro mês grátis uma vez. Cancele quando quiser no portal de cobrança.",
    mode_label: "Como você vai usar?",
    mode_cloud: "Rodar minha casa para mim",
    mode_cloud_hint: "Os celulares enviam direto para a nuvem. Sem computador em casa.",
    mode_linked: "Guardar uma cópia da minha casa",
    mode_linked_hint: "Vincule o computador da sua casa para manter uma cópia fora de casa.",
    interval_label: "Cobrança",
    monthly: "Mensal — R$ 15 / mês (US$ 3 / 3 €)",
    yearly: "Anual — R$ 149 / ano (US$ 29 / 29 €)",
    email_label: "E-mail",
    email_needed: "Digite seu endereço de e-mail.",
    trial_note: "A Stripe mostra o valor exato na sua moeda antes de você confirmar.",
    go: "Ir para o pagamento",
    opening: "Abrindo pagamento…",
    done_trial: "Obrigado! Seu mês grátis começou.",
    done_paid: "Obrigado! Seu plano na nuvem está ativo.",
    done_detail: "Seu acesso está a caminho do seu e-mail. Verifique sua caixa de entrada para ver sua senha temporária.",
    manage_billing: "Portal de cobrança",
    manage_billing_hint: "Recibos, forma de pagamento ou cancelar seu plano",
};
