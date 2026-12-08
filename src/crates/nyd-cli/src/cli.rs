use clap::{Args, Parser, Subcommand};

#[derive(Parser, Debug)]
#[command(
    name = "nyd",
    author = "NotYetDone Contributors",
    version,
    about = "Modern local-first task manager and sync CLI"
)]
pub struct Cli {
    /// Format output as JSON for machine parsing / AI agents
    #[arg(long, global = true)]
    pub json: bool,

    /// Path to local SQLite database (default: ~/.local/share/nyd/nyd.db)
    #[arg(long, global = true)]
    pub db: Option<String>,

    /// URL of the remote NotYetDone server
    #[arg(long, global = true)]
    pub server: Option<String>,

    /// API authentication token for the remote server
    #[arg(long, global = true)]
    pub token: Option<String>,

    /// Target workspace ID
    #[arg(long, short = 'w', global = true)]
    pub workspace: Option<String>,

    #[command(subcommand)]
    pub command: Command,
}

#[derive(Subcommand, Debug)]
pub enum Command {
    /// Manage tasks
    Task(TaskEntity),

    /// Manage projects
    Project(ProjectEntity),

    /// Manage workspaces
    #[command(alias = "ws")]
    Workspace(WorkspaceEntity),

    /// Read and update client configuration
    Config(ConfigEntity),

    /// Authenticate with remote server (login, register, status)
    Auth(AuthEntity),

    /// Import tasks and projects from external formats (json, todoist)
    Import(ImportEntity),

    /// Export tasks and projects to external formats (json, todoist)
    Export(ExportEntity),

    /// Synchronize local database with remote server
    Sync(SyncArgs),

    /// Launch the local Web UI backed by the CLI database
    Webui(WebuiArgs),
}

#[derive(Args, Debug)]
pub struct TaskEntity {
    #[command(subcommand)]
    pub action: TaskAction,
}

#[derive(Subcommand, Debug)]
pub enum TaskAction {
    /// List tasks in workspace
    #[command(alias = "ls")]
    List {
        /// Include completed and deleted tasks
        #[arg(long, short = 'a')]
        all: bool,

        /// Filter by project ID or name
        #[arg(long, short = 'p')]
        project: Option<String>,

        /// Filter by priority (1=Urgent, 2=High, 3=Medium, 4=Low)
        #[arg(long)]
        priority: Option<i16>,

        /// Filter by status (todo, in_progress, done, archived)
        #[arg(long)]
        status: Option<String>,

        /// Filter tasks due on or before date (YYYY-MM-DD)
        #[arg(long)]
        due: Option<String>,

        /// Full-text search task title and description
        #[arg(long, short = 'q')]
        search: Option<String>,
    },

    /// Get details of a single task
    Get {
        /// Task ID or unique prefix
        id: String,
    },

    /// Create a new task
    #[command(alias = "add", alias = "new")]
    Create {
        /// Title of the task
        title: String,

        /// Detailed Markdown description
        #[arg(long, short = 'd')]
        desc: Option<String>,

        /// Project ID or name
        #[arg(long, short = 'p')]
        project: Option<String>,

        /// Priority (1=Urgent, 2=High, 3=Medium, 4=Low)
        #[arg(long)]
        priority: Option<i16>,

        /// Due date (YYYY-MM-DD or relative like today, tomorrow)
        #[arg(long)]
        due: Option<String>,

        /// Deadline date (YYYY-MM-DD)
        #[arg(long)]
        deadline: Option<String>,

        /// Duration estimate (e.g. 30m, 2h)
        #[arg(long)]
        duration: Option<String>,

        /// Comma-separated labels
        #[arg(long)]
        labels: Option<String>,

        /// Synchronize changes immediately to remote server
        #[arg(long, short = 's')]
        sync: bool,
    },

    /// Update an existing task
    #[command(alias = "edit", alias = "set")]
    Update {
        /// Task ID or unique prefix
        id: String,

        /// New title
        #[arg(long)]
        title: Option<String>,

        /// New Markdown description
        #[arg(long, short = 'd')]
        desc: Option<String>,

        /// New project ID or name
        #[arg(long, short = 'p')]
        project: Option<String>,

        /// Clear assigned project
        #[arg(long)]
        clear_project: bool,

        /// New priority (1=Urgent, 2=High, 3=Medium, 4=Low)
        #[arg(long)]
        priority: Option<i16>,

        /// New status (todo, in_progress, done, archived)
        #[arg(long)]
        status: Option<String>,

        /// New due date (YYYY-MM-DD)
        #[arg(long)]
        due: Option<String>,

        /// Clear due date
        #[arg(long)]
        clear_due: bool,

        /// New deadline date (YYYY-MM-DD)
        #[arg(long)]
        deadline: Option<String>,

        /// New duration estimate (e.g. 30m, 2h)
        #[arg(long)]
        duration: Option<String>,

        /// Add comma-separated labels
        #[arg(long)]
        add_labels: Option<String>,

        /// Remove comma-separated labels
        #[arg(long)]
        remove_labels: Option<String>,

        /// Synchronize changes immediately to remote server
        #[arg(long, short = 's')]
        sync: bool,
    },

    /// Mark a task as completed
    #[command(alias = "done", alias = "close")]
    Complete {
        /// Task ID or unique prefix
        id: String,

        /// Synchronize changes immediately to remote server
        #[arg(long, short = 's')]
        sync: bool,
    },

    /// Reopen a completed task
    #[command(alias = "reopen", alias = "undo")]
    Uncomplete {
        /// Task ID or unique prefix
        id: String,

        /// Synchronize changes immediately to remote server
        #[arg(long, short = 's')]
        sync: bool,
    },

    /// Delete a task
    #[command(alias = "rm", alias = "del")]
    Delete {
        /// Task ID or unique prefix
        id: String,

        /// Synchronize changes immediately to remote server
        #[arg(long, short = 's')]
        sync: bool,
    },

    /// Restore a deleted task
    Restore {
        /// Task ID or unique prefix
        id: String,

        /// Synchronize changes immediately to remote server
        #[arg(long, short = 's')]
        sync: bool,
    },
}

#[derive(Args, Debug)]
pub struct ProjectEntity {
    #[command(subcommand)]
    pub action: ProjectAction,
}

#[derive(Subcommand, Debug)]
pub enum ProjectAction {
    /// List projects in workspace
    #[command(alias = "ls")]
    List {
        /// Include deleted projects
        #[arg(long, short = 'a')]
        all: bool,
    },

    /// Get details of a single project
    Get {
        /// Project ID or name
        id: String,
    },

    /// Create a new project
    #[command(alias = "add", alias = "new")]
    Create {
        /// Name of the project
        name: String,

        /// Description of the project
        #[arg(long, short = 'd')]
        desc: Option<String>,

        /// Parent project ID
        #[arg(long)]
        parent: Option<String>,

        /// Synchronize changes immediately to remote server
        #[arg(long, short = 's')]
        sync: bool,
    },

    /// Update a project
    #[command(alias = "edit", alias = "set")]
    Update {
        /// Project ID or name
        id: String,

        /// New project name
        #[arg(long)]
        name: Option<String>,

        /// New project description
        #[arg(long, short = 'd')]
        desc: Option<String>,

        /// New parent project ID
        #[arg(long)]
        parent: Option<String>,

        /// Synchronize changes immediately to remote server
        #[arg(long, short = 's')]
        sync: bool,
    },

    /// Delete a project
    #[command(alias = "rm", alias = "del")]
    Delete {
        /// Project ID or name
        id: String,

        /// Synchronize changes immediately to remote server
        #[arg(long, short = 's')]
        sync: bool,
    },
}

#[derive(Args, Debug)]
pub struct WorkspaceEntity {
    #[command(subcommand)]
    pub action: WorkspaceAction,
}

#[derive(Subcommand, Debug)]
pub enum WorkspaceAction {
    /// List known workspaces (local & remote if configured)
    #[command(alias = "ls")]
    List,

    /// Show current default workspace
    Current,

    /// Switch active workspace
    Switch {
        /// Workspace ID
        id: String,
    },

    /// Create a new workspace
    #[command(alias = "new")]
    Create {
        /// Workspace name
        name: String,

        /// Synchronize changes immediately to remote server
        #[arg(long, short = 's')]
        sync: bool,
    },

    /// List members of a workspace (requires remote server)
    Members {
        /// Target workspace ID (defaults to active workspace)
        workspace_id: Option<String>,
    },

    /// Invite a user to a workspace (requires remote server)
    Invite {
        /// Username or email address
        user: String,

        /// Workspace role: owner, admin, member, viewer
        #[arg(long, default_value = "member")]
        role: String,

        /// Target workspace ID (defaults to active workspace)
        #[arg(long)]
        workspace_id: Option<String>,
    },
}

#[derive(Args, Debug)]
pub struct ConfigEntity {
    #[command(subcommand)]
    pub action: ConfigAction,
}

#[derive(Subcommand, Debug)]
pub enum ConfigAction {
    /// Show current configuration
    #[command(alias = "list", alias = "ls")]
    Show,

    /// Get value of a config key
    Get {
        /// Config key (server_url, token, workspace_id, user_id, db_path)
        key: String,
    },

    /// Set value of a config key
    Set {
        /// Config key (server_url, token, workspace_id, user_id, db_path)
        key: String,
        /// New value
        value: String,
    },
}

#[derive(Args, Debug)]
pub struct AuthEntity {
    #[command(subcommand)]
    pub action: AuthAction,
}

#[derive(Subcommand, Debug)]
pub enum AuthAction {
    /// Log in to remote server and save credentials
    Login {
        /// Remote server hostname or URL (defaults to https://)
        #[arg(value_name = "SERVER")]
        target: Option<String>,

        /// Username (optional when authenticating with --token)
        #[arg(long, short = 'u')]
        username: Option<String>,

        /// Password (optional when authenticating with --token)
        #[arg(long, short = 'p')]
        password: Option<String>,

        /// Remote server URL
        #[arg(long)]
        server: Option<String>,
    },

    /// Register a new account on remote server
    #[command(alias = "signup")]
    Register {
        /// Username
        #[arg(long, short = 'u')]
        username: String,

        /// Password
        #[arg(long, short = 'p')]
        password: String,

        /// Display name
        #[arg(long)]
        name: Option<String>,

        /// Email address
        #[arg(long)]
        email: Option<String>,

        /// Remote server URL
        #[arg(long)]
        server: Option<String>,
    },

    /// Show current remote authentication status
    #[command(alias = "whoami")]
    Status,
}

#[derive(Args, Debug)]
pub struct SyncArgs {
    /// Workspace ID to sync (defaults to active workspace)
    #[arg(long)]
    pub workspace_id: Option<String>,
}

#[derive(Args, Debug)]
pub struct WebuiArgs {
    /// Address to bind the local Web UI HTTP server to (e.g. 127.0.0.1:4000)
    #[arg(long, default_value = "127.0.0.1:4000")]
    pub bind: String,

    /// Pass additional arguments through
    #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
    pub args: Vec<String>,
}

#[derive(Args, Debug)]
pub struct ImportEntity {
    #[command(subcommand)]
    pub action: ImportAction,
}

#[derive(Subcommand, Debug)]
pub enum ImportAction {
    /// Import from NotYetDone JSON format
    Json {
        /// Input file path (reads from stdin if omitted or '-')
        file: Option<std::path::PathBuf>,

        /// Assign imported tasks to this project ID or name
        #[arg(long, short = 'p')]
        project: Option<String>,

        /// Synchronize changes immediately to remote server
        #[arg(long, short = 's')]
        sync: bool,
    },

    /// Import from Todoist JSON export or live REST API
    Todoist {
        /// Todoist JSON file path (reads from stdin if '-')
        file: Option<std::path::PathBuf>,

        /// Todoist personal API token (fetches live tasks & projects if no file provided)
        #[arg(long = "todoist-token", short = 't')]
        token: Option<String>,

        /// Assign imported tasks to this project ID or name
        #[arg(long, short = 'p')]
        project: Option<String>,

        /// Synchronize changes immediately to remote server
        #[arg(long, short = 's')]
        sync: bool,
    },
}

#[derive(Args, Debug)]
pub struct ExportEntity {
    #[command(subcommand)]
    pub action: ExportAction,
}

#[derive(Subcommand, Debug)]
pub enum ExportAction {
    /// Export to NotYetDone JSON format
    Json {
        /// Output file path (defaults to stdout if omitted or '-')
        #[arg(long, short = 'o')]
        file: Option<std::path::PathBuf>,

        /// Filter export by project ID or name
        #[arg(long, short = 'p')]
        project: Option<String>,

        /// Include completed tasks
        #[arg(long, short = 'a')]
        all: bool,
    },

    /// Export to Todoist-compatible JSON format
    Todoist {
        /// Output file path (defaults to stdout if omitted or '-')
        #[arg(long, short = 'o')]
        file: Option<std::path::PathBuf>,

        /// Filter export by project ID or name
        #[arg(long, short = 'p')]
        project: Option<String>,

        /// Include completed tasks
        #[arg(long, short = 'a')]
        all: bool,
    },
}
