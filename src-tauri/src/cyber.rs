//! Ajouts de CYBER WATCH Installateur à WatchBridge : le serveur de connexion se choisit
//! tout seul, et la clé de signature d'un ancien outil est reprise.
use crate::error::AppError;
use futures::future::join_all;
use isideload::{
    sideload::cert_identity::{is_private_key, private_key_storage_key},
    util::{keyring_storage::KeyringStorage, storage::SideloadingStorage},
};
use std::time::{Duration, Instant};

/// Serveurs publics connus, du plus sûr au moins sûr.
const SERVERS: [&str; 4] = [
    "ani3.stikstore.app",
    "ani.iloader.app",
    "mac-ani.jkcoxson.com",
    "new.ani.sidestore.io",
];
const PATIENCE: Duration = Duration::from_secs(6);
/// Au plus trois serveurs par connexion : insister davantage ne servirait à rien.
pub(crate) const ATTEMPTS: usize = 3;

/// Outils déjà utilisés sur ce PC. On y lit la clé de signature, on n'y écrit jamais.
const EARLIER_TOOLS: [&str; 2] = ["iloader", "io.github.adminzachary.watchbridge"];

fn address(server: &str) -> String {
    let server = server.trim().trim_end_matches('/');
    if server.starts_with("http://") || server.starts_with("https://") {
        server.into()
    } else {
        format!("https://{server}")
    }
}

fn candidates(chosen: &str, known: &[&str]) -> Vec<String> {
    let mut list = Vec::new();
    for server in std::iter::once(chosen).chain(known.iter().copied()) {
        let url = address(server);
        if !server.trim().is_empty() && !list.contains(&url) {
            list.push(url);
        }
    }
    list
}

/// Les serveurs qui répondent maintenant : celui choisi d'abord, puis du plus rapide au plus lent.
/// La question posée est publique : elle n'envoie ni compte ni appareil.
async fn answering(list: Vec<String>, patience: Duration) -> Vec<String> {
    let Ok(client) = reqwest::Client::builder().timeout(patience).build() else {
        return Vec::new();
    };
    let checks = list.into_iter().enumerate().map(|(rank, url)| {
        let client = client.clone();
        async move {
            let start = Instant::now();
            let answer = client.get(format!("{url}/v3/client_info")).send().await.ok()?;
            answer
                .status()
                .is_success()
                .then(|| (rank != 0, start.elapsed(), url))
        }
    });
    let mut alive: Vec<_> = join_all(checks).await.into_iter().flatten().collect();
    alive.sort();
    alive.into_iter().map(|(_, _, url)| url).collect()
}

/// Dans quel ordre essayer les serveurs. Si aucun ne répond, on tente quand même : l'erreur dira pourquoi.
pub(crate) async fn servers(chosen: &str) -> Vec<String> {
    let list = candidates(chosen, &SERVERS);
    let mut order = answering(list.clone(), PATIENCE).await;
    if order.is_empty() {
        order = list;
    }
    order.truncate(ATTEMPTS);
    order
}

/// Vrai si la panne vient du serveur : jamais pour un mot de passe refusé, qu'il ne faut pas renvoyer.
pub(crate) fn is_server_fault(error: &AppError) -> bool {
    matches!(error, AppError::Anisette(_))
}

/// Pour l'écran : combien de serveurs répondent.
#[tauri::command]
pub async fn sign_in_servers(chosen: String) -> usize {
    answering(candidates(&chosen, &SERVERS), PATIENCE).await.len()
}

fn adopt(own: &dyn SideloadingStorage, earlier: &[&dyn SideloadingStorage], name: &str) -> bool {
    match own.retrieve_data(name) {
        Ok(Some(key)) if !key.is_empty() => return false,
        Err(_) => return false,
        _ => {}
    }
    for tool in earlier {
        if let Ok(Some(key)) = tool.retrieve_data(name)
            && is_private_key(&key)
        {
            return own.store_data(name, &key).is_ok();
        }
    }
    false
}

/// Un compte gratuit n'a droit qu'à très peu de certificats, et chaque outil en crée un.
/// Reprendre la clé déjà enregistrée sur ce PC évite d'en demander un de plus.
pub(crate) fn adopt_signing_key(own: &dyn SideloadingStorage, email: &str) -> bool {
    let tools = EARLIER_TOOLS.map(|name| KeyringStorage::new(name.into()));
    let tools: Vec<&dyn SideloadingStorage> =
        tools.iter().map(|t| t as &dyn SideloadingStorage).collect();
    adopt(own, &tools, &private_key_storage_key(email))
}

#[cfg(test)]
mod tests {
    use super::*;
    use isideload::util::storage::InMemoryStorage;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    async fn server(status: &'static str, delay: u64) -> String {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        tokio::spawn(async move {
            while let Ok((mut socket, _)) = listener.accept().await {
                let mut request = [0; 2048];
                let _ = socket.read(&mut request).await;
                tokio::time::sleep(Duration::from_millis(delay)).await;
                let _ = socket
                    .write_all(
                        format!("HTTP/1.1 {status}\r\nContent-Length: 2\r\nConnection: close\r\n\r\n{{}}")
                            .as_bytes(),
                    )
                    .await;
            }
        });
        url
    }

    #[test]
    fn chosen_server_comes_first_and_once() {
        let list = candidates("ani.iloader.app/", &SERVERS);
        assert_eq!(list[0], "https://ani.iloader.app");
        assert_eq!(list.len(), SERVERS.len());
        assert_eq!(candidates(" ", &SERVERS).len(), SERVERS.len());
        assert_eq!(candidates("http://localhost:1", &[]), ["http://localhost:1"]);
    }

    #[tokio::test]
    async fn broken_and_silent_servers_are_skipped() {
        let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
        let (broken, silent) = (server("503 Busy", 0).await, server("200 OK", 5000).await);
        let (slow, quick) = (server("200 OK", 300).await, server("200 OK", 0).await);
        let gone = "http://127.0.0.1:9".to_string();
        let order = answering(
            vec![broken, silent, gone, slow.clone(), quick.clone()],
            Duration::from_millis(1500),
        )
        .await;
        assert_eq!(order, [quick.clone(), slow.clone()]);
        // Le serveur choisi par l'utilisateur garde la priorité s'il répond, même plus lent.
        let order = answering(vec![slow.clone(), quick.clone()], Duration::from_millis(1500)).await;
        assert_eq!(order, [slow, quick]);
    }

    #[test]
    fn a_refused_password_is_never_sent_again() {
        assert!(is_server_fault(&AppError::Anisette("x".into())));
        assert!(!is_server_fault(&AppError::Auth("x".into())));
        assert!(!is_server_fault(&AppError::AccountLocked("x".into())));
        assert!(!is_server_fault(&AppError::Misc("x".into())));
    }

    #[test]
    fn earlier_key_is_taken_only_when_missing_and_valid() {
        let (own, wrong, earlier) = (
            InMemoryStorage::new(),
            InMemoryStorage::new(),
            InMemoryStorage::new(),
        );
        let key = isideload::sideload::cert_identity::new_private_key().unwrap();
        wrong.store_data("k", b"pas une cle").unwrap();
        assert!(!adopt(&own, &[&wrong], "k"));
        assert_eq!(own.retrieve_data("k").unwrap(), None);
        earlier.store_data("k", &key).unwrap();
        assert!(adopt(&own, &[&wrong, &earlier], "k"));
        assert_eq!(own.retrieve_data("k").unwrap(), Some(key.clone()));
        // La clé déjà en place n'est pas remplacée, et l'ancien outil garde la sienne.
        assert!(!adopt(&own, &[&earlier], "k"));
        assert_eq!(earlier.retrieve_data("k").unwrap(), Some(key));
    }
}
