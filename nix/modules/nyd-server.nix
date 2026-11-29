{ self ? null }:
{ config, lib, pkgs, ... }:

let
  cfg = config.services.nyd-server;
  defaultPkg =
    if pkgs ? nyd-server then
      pkgs.nyd-server
    else if self != null && self ? packages.${pkgs.system}.nyd-server then
      self.packages.${pkgs.system}.nyd-server
    else
      throw "services.nyd-server: Please configure services.nyd-server.package or include the nyd overlay.";
in
{
  options.services.nyd-server = {
    enable = lib.mkEnableOption "NotYetDone (nyd) sync server";

    package = lib.mkOption {
      type = lib.types.package;
      default = defaultPkg;
      defaultText = lib.literalExpression "pkgs.nyd-server";
      description = "The nyd-server package to use.";
    };

    host = lib.mkOption {
      type = lib.types.str;
      default = "0.0.0.0";
      description = "Host IP address or hostname to bind to.";
    };

    port = lib.mkOption {
      type = lib.types.port;
      default = 4000;
      description = "TCP port number to listen on.";
    };

    databaseUrl = lib.mkOption {
      type = lib.types.str;
      default = "nyd.db";
      example = "postgresql://nyd:secret@localhost/nyd";
      description = ''
        Database path (SQLite file relative to dataDir or absolute) or
        PostgreSQL connection URL (e.g. postgresql://user:pass@host/db).
      '';
    };

    dataDir = lib.mkOption {
      type = lib.types.path;
      default = "/var/lib/nyd-server";
      description = "State and data directory for the server.";
    };

    user = lib.mkOption {
      type = lib.types.str;
      default = "nyd-server";
      description = "User account under which nyd-server runs.";
    };

    group = lib.mkOption {
      type = lib.types.str;
      default = "nyd-server";
      description = "Group under which nyd-server runs.";
    };

    environmentFile = lib.mkOption {
      type = lib.types.nullOr lib.types.path;
      default = null;
      example = "/run/secrets/nyd-server.env";
      description = "Environment file containing secrets (e.g., DATABASE_URL, tokens).";
    };

    openFirewall = lib.mkOption {
      type = lib.types.bool;
      default = false;
      description = "Whether to automatically open the listening port in the firewall.";
    };

    serveUi = lib.mkOption {
      type = lib.types.bool;
      default = true;
      description = "Whether to serve the bundled web UI.";
    };

    enableGraphiql = lib.mkOption {
      type = lib.types.bool;
      default = false;
      description = "Whether to enable the interactive GraphiQL interface at /graphiql.";
    };

    allowRegistration = lib.mkOption {
      type = lib.types.bool;
      default = true;
      description = "Whether to allow new users to register accounts publicly.";
    };

    extraArgs = lib.mkOption {
      type = lib.types.listOf lib.types.str;
      default = [ ];
      example = [ "--verbose" ];
      description = "Extra command-line arguments to pass to nyd-server.";
    };

    environment = lib.mkOption {
      type = lib.types.attrsOf lib.types.str;
      default = { };
      example = { RUST_LOG = "info,nyd_server=debug"; };
      description = "Additional environment variables to set for the service.";
    };
  };

  config = lib.mkIf cfg.enable {
    networking.firewall.allowedTCPPorts = lib.optional cfg.openFirewall cfg.port;

    users.users = lib.optionalAttrs (cfg.user == "nyd-server") {
      nyd-server = {
        isSystemUser = true;
        group = cfg.group;
        home = cfg.dataDir;
        createHome = true;
        description = "NotYetDone server service user";
      };
    };

    users.groups = lib.optionalAttrs (cfg.group == "nyd-server") {
      nyd-server = { };
    };

    systemd.services.nyd-server = {
      description = "NotYetDone (nyd) Task Sync Server";
      wantedBy = [ "multi-user.target" ];
      after = [ "network.target" ]
        ++ lib.optional (lib.hasPrefix "postgres" cfg.databaseUrl) "postgresql.service";

      environment = {
        NYD_BIND_ADDR = "${cfg.host}:${toString cfg.port}";
        DATABASE_URL = cfg.databaseUrl;
        NYD_SERVE_UI = if cfg.serveUi then "1" else "0";
        NYD_ENABLE_GRAPHIQL = if cfg.enableGraphiql then "1" else "0";
        NYD_ALLOW_REGISTRATION = if cfg.allowRegistration then "true" else "false";
      } // cfg.environment;

      serviceConfig = {
        Type = "simple";
        User = cfg.user;
        Group = cfg.group;
        WorkingDirectory = cfg.dataDir;
        StateDirectory = lib.mkIf (cfg.dataDir == "/var/lib/nyd-server") "nyd-server";
        EnvironmentFile = lib.optional (cfg.environmentFile != null) cfg.environmentFile;
        ExecStart = lib.escapeShellArgs (
          [
            "${cfg.package}/bin/nyd-server"
            "serve"
            "--bind"
            "${cfg.host}:${toString cfg.port}"
            "--db"
            cfg.databaseUrl
          ]
          ++ lib.optional (!cfg.serveUi) "--no-ui"
          ++ lib.optional cfg.enableGraphiql "--enable-graphiql"
          ++ lib.optional (!cfg.allowRegistration) "--disable-registration"
          ++ cfg.extraArgs
        );
        Restart = "always";
        RestartSec = "5s";

        # Hardening
        NoNewPrivileges = true;
        ProtectSystem = "strict";
        ProtectHome = true;
        PrivateTmp = true;
        ReadWritePaths = [ cfg.dataDir ];
      };
    };
  };
}
