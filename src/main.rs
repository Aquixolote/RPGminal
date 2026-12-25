mod historia;
mod jogadores;
mod npcs;
mod sistemas;
mod telas;

use ratatui::crossterm::event;

fn main() -> std::io::Result<()> {
    let mut terminal = ratatui::init();
    terminal.draw(telas::jogo::tela_jogo)?;
    event::read()?; // espera uma tecla
    ratatui::restore();
    Ok(())
}
