// SPDX-License-Identifier: GPL-3.0-or-later

use super::key::Key::{self, *};
use super::template::Template;

pub fn text(key: Key) -> &'static str {
    match key {
        MenuSettings => "Ajustes…",
        MenuOpenConfig => "Abrir arquivo de configuração",
        MenuReloadConfig => "Recarregar arquivo de configuração",
        MenuQuit => "Encerrar",
        MenuPermissions => "Permissões…",
        MenuEdit => "Editar",
        MenuCopy => "Copiar",
        MenuSelectAll => "Selecionar tudo",
        MenuWindow => "Janela",
        MenuMinimize => "Minimizar",
        MenuClose => "Fechar",
        PermissionsIntro => {
            "O Alt Tab Mac precisa de uma permissão do macOS para funcionar. Siga os passos abaixo; o status se atualiza sozinho."
        }
        AccessibilityTitle => "1. Acessibilidade (obrigatória)",
        AccessibilityText => {
            "Necessária para capturar o atalho e alternar entre janelas. Clique no botão e ative o Alt Tab Mac na lista que se abre."
        }
        ScreenRecordingTitle => "2. Gravação de tela (opcional)",
        ScreenRecordingText => {
            "Só é necessária para as pré-visualizações das janelas; sem ela, o ícone do app aparece no lugar. Reinicie o app depois de conceder."
        }
        PermissionGranted => "✓ Concedida",
        PermissionMissing => "Não concedida",
        OpenSystemSettings => "Abrir Ajustes do Sistema",
        RestartApp => "Reiniciar o app",
        PermissionsReady => "Tudo pronto, o Alt Tab Mac está funcionando. Pressione ⌘Tab para testar.",
        PermissionsWaiting => "Aguardando a permissão de Acessibilidade…",
        PermissionLostAfterUpdate => "Não funciona após a atualização",
        PermissionsLostAfterUpdate => {
            "O macOS trata o app atualizado como um app novo, então a permissão antiga não vale mais, mesmo parecendo ativada. Clique em “Redefinir permissão” e ative o Alt Tab Mac de novo na lista que se abre."
        }
        ResetPermission => "Redefinir permissão",

        SettingsTitle => "Ajustes do Alt Tab Mac",
        TabGeneral => "Geral",
        TabShortcuts => "Atalhos",
        TabAppearance => "Aparência",
        TabWindows => "Janelas",
        TabPermissions => "Permissões",
        TabAbout => "Sobre",

        Startup => "Inicialização",
        LaunchAtLogin => "Abrir ao iniciar sessão",
        ShowStatusItem => "Mostrar ícone na barra de menus",
        StatusItemNote => "Com o ícone oculto, abra o app de novo (Finder ou Spotlight) para ver os ajustes.",
        Mouse => "Mouse",
        MouseSelection => "Seleção com o mouse no painel",
        MouseSelectionNote => "Quando ativada, passar o mouse seleciona um item e clicar alterna para aquela janela.",
        Panel => "Painel",
        ShowDelay => "Atraso do painel",
        Immediately => "Imediatamente",
        ShowDelayNote => "Se o atalho for solto antes do atraso, a troca acontece sem mostrar o painel.",
        PanelScreen => "Mostrar o painel em",
        ScreenFilter => "Filtro “Tela atual”",
        ActiveWindowScreen => "Tela da janela ativa",
        CursorScreen => "Tela com o ponteiro",
        PrimaryScreen => "Tela principal",
        AllScreens => "Todas as telas",
        Language => "Idioma",
        LanguageSystem => "Idioma do sistema",
        Logs => "Registros",
        LogLevel => "Nível de registro",
        LogLevelError => "Somente erros",
        LogLevelWarn => "Avisos e erros",
        LogLevelInfo => "Informações",
        LogLevelDebug => "Detalhado (depuração)",
        LogLevelTrace => "Muito detalhado",
        LogsNote => {
            "Ao relatar um problema, defina o nível como “Detalhado”, reproduza o problema e envie o arquivo de registro. O arquivo guarda as 2000 linhas mais recentes."
        }
        ShowLogFile => "Mostrar o registro no Finder",
        ReportProblemNote => {
            "Para relatar um problema, copie as informações de diagnóstico e cole-as no relato. Elas não contêm títulos de janelas nem outros dados pessoais."
        }
        CopyDiagnostics => "Copiar informações de diagnóstico",
        ReportProblem => "Relatar um problema no GitHub…",
        Updates => "Atualizações",
        CheckForUpdates => "Verificar atualizações uma vez por dia",
        UpdatesNote => "Só pede ao GitHub o número da versão mais recente; nada sobre você é enviado.",
        CheckNow => "Verificar agora",
        UpToDate => "Você está com a versão mais recente.",
        CheckingForUpdates => "Verificando…",
        UpdateCheckFailed => "Erro de rede; não foi possível verificar atualizações.",
        DownloadUpdate => "Baixar…",

        Theme => "Tema",
        ThemeSystem => "Sistema",
        ThemeLight => "Claro",
        ThemeDark => "Escuro",
        Orientation => "Orientação",
        OrientationHorizontal => "Horizontal (lado a lado, título embaixo)",
        OrientationVertical => "Vertical (empilhados, título à direita)",
        Sort => "Ordem",
        SortRecent => "Usadas recentemente",
        SortAppName => "Nome do app",
        SortGrouped => "Agrupadas por app",
        Items => "Itens",
        ItemSize => "Tamanho dos itens",
        IconSize => "Tamanho dos ícones",
        SizeSmall => "Pequeno",
        SizeMedium => "Médio",
        SizeLarge => "Grande",
        SizeExtraLarge => "Muito grande",
        ItemPadding => "Margem interna dos itens",
        ItemSpacing => "Espaço entre os itens",
        StyleNote => "O estilo (ícones / pré-visualizações / lista) é escolhido para cada atalho na aba Atalhos.",
        Text => "Texto",
        FontFamily => "Fonte",
        SystemFont => "Fonte do sistema",
        FontSize => "Tamanho da fonte",
        TitleLines => "Linhas do título",
        OneLine => "1 linha",
        TwoLines => "2 linhas",
        ThreeLines => "3 linhas",

        WindowKinds => "Tipos de janela exibidos",
        FloatingPanels => "Painéis flutuantes",
        FloatingPanelsNote => "Fontes, Cores, paletas de ferramentas.",
        FinderWithoutWindows => "Listar o Finder quando não tiver janelas",
        AlwaysListedNote => {
            "Janelas comuns, janelas sempre no topo e diálogos (inclusive os que bloqueiam a janela principal) são sempre listados."
        }
        SheetsNote => "Folhas presas a uma janela (Salvar, Imprimir) nunca aparecem como itens separados.",
        Blacklist => "Lista de exclusão",
        BlacklistNote => "As janelas destes apps nunca são mostradas.",
        Remove => "Remover",
        AddApp => "Adicionar app",
        ChooseApp => "Escolha um app…",

        ShortcutsIntro => "Para mudar as teclas, clique no botão “Teclas” e pressione a nova combinação.",
        Enabled => "Ativado",
        Delete => "Apagar",
        Keys => "Teclas",
        Style => "Estilo",
        StyleIcons => "Ícones",
        StylePreviews => "Pré-visualizações",
        StylePreviewsWithIcon => "Pré-visualizações + ícone no canto",
        StyleList => "Lista",
        Apps => "Apps",
        AllApps => "Todos os apps",
        CurrentApp => "App atual",
        Spaces => "Mesas",
        AllSpaces => "Todas as mesas",
        CurrentSpace => "Mesa atual",
        Screens => "Telas",
        CurrentScreen => "Tela atual",
        MinimizedWindows => "Janelas minimizadas",
        HiddenApps => "Apps ocultos",
        AppsWithoutWindows => "Apps sem janelas",
        NoOpenWindows => "nenhuma janela aberta",
        Show => "Mostrar",
        ShowAtEnd => "Mostrar no fim",
        Hide => "Ocultar",
        AddShortcut => "+ Adicionar atalho",
        PanelKeys => "Teclas com o painel aberto",
        CloseWindow => "Fechar janela",
        Minimize => "Minimizar",
        QuitApp => "Encerrar o app",
        HideApp => "Ocultar o app",
        PressKeys => "Pressione as teclas… (Esc: cancelar)",

        Donate => "Doar",
        DonateNote => {
            "O Alt Tab Mac é gratuito e sempre será. Como desenvolvedor que se incomoda muito com projetos que começam como código aberto e depois passam a ser pagos, e com a cobrança por coisas simples, criei este projeto para todos vocês. Ainda assim, se quiser me apoiar com uma doação, pode enviar o valor que quiser para os meus endereços de criptomoedas abaixo. Isso me deixaria muito feliz. No futuro, vou listar aqui quem doou. Desde já, obrigado!"
        }
        Copy => "Copiar",
        Copied => "Copiado ✓",

        AppDescription => "Um alternador de janelas rápido para o macOS.",
        PanelLatencyUnknown => "Pressione o atalho algumas vezes para ver a rapidez com que o painel abre.",
        License => "Licença",
        LicenseText => {
            "Software livre distribuído sob a GNU General Public License 3.0 (ou posterior). O uso em software de código fechado exige uma licença comercial separada."
        }
    }
}

pub fn template(template: Template, value: &str) -> String {
    match template {
        Template::ScreenName => format!("Tela: {value}"),
        Template::ShortcutTitle => format!("Atalho {value}"),
        Template::Version => format!("Versão {value}"),
        Template::ConfigFile => format!("Arquivo de configuração: {value}"),
        Template::UpdateAvailable => format!("A versão {value} está disponível."),
        Template::UpdateAvailableMenu => format!("Atualização disponível: {value}…"),
        Template::PanelLatency => {
            format!("O painel abre {value} depois que o atalho chega (mediana dos últimos acionamentos).")
        }
    }
}
