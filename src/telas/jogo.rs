use ratatui::Frame;
use ratatui::layout::{Constraint, Layout};
use ratatui::widgets::Block;

pub fn tela_jogo(frame: &mut Frame) {
    use Constraint::{Length, Min};

    // corte 1: três colunas
    let horizontal = Layout::horizontal([Length(22), Min(40), Length(18)]);
    let [personagem, meio, dados] = horizontal.areas(frame.area());

    // corte 2: história em cima, resposta embaixo
    let [historia, resposta] = Layout::vertical([Min(0), Length(3)]).areas(meio);

    // corte 3: coluna do personagem
    let [vida, nome, atributos, inventario] =
        Layout::vertical([Length(3), Length(4), Length(6), Min(0)]).areas(personagem);

    frame.render_widget(Block::bordered().title("Vida"), vida);
    frame.render_widget(Block::bordered().title("Nome e idade"), nome);
    frame.render_widget(Block::bordered().title("Atributos"), atributos);
    frame.render_widget(Block::bordered().title("Inventário"), inventario);
    frame.render_widget(Block::bordered().title("História"), historia);
    frame.render_widget(Block::bordered().title("Resposta"), resposta);
    frame.render_widget(Block::bordered().title("Dados"), dados);
}
