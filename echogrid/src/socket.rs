use crate::{UserToken, state::EchoGridState};
use axum::extract::ws::WebSocket;
use std::sync::Arc;

pub async fn dm_socket(socket: WebSocket, user_token: UserToken, state: Arc<EchoGridState>) {
    state
        .connection_manager
        .handle_connection(socket, user_token)
        .await;
}
