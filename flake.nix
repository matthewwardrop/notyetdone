{
  description = "NotYetDone (nyd) - Multi-user local-first CRDT task database and sync engine";

  inputs = {
    nixpkgs.url = "flake:nixpkgs";
  };

  outputs = { self, nixpkgs }:
    let
      supportedSystems = [ "x86_64-linux" "aarch64-linux" "x86_64-darwin" "aarch64-darwin" ];
      forAllSystems = nixpkgs.lib.genAttrs supportedSystems;
      pkgsFor = system: import nixpkgs { inherit system; };
    in
    {
      packages = forAllSystems (system:
        let
          pkgs = pkgsFor system;
          lib = pkgs.lib;
          nyd-web = pkgs.buildNpmPackage {
            pname = "nyd-web";
            version = "0.2.4";
            src = ./src/web;
            npmDeps = pkgs.importNpmLock {
              npmRoot = ./src/web;
            };
            npmConfigHook = pkgs.importNpmLock.npmConfigHook;
            installPhase = ''
              cp -r dist $out
            '';
          };
        in
        {
          inherit nyd-web;

          nyd = pkgs.rustPlatform.buildRustPackage {
            pname = "nyd";
            version = "0.2.4";
            src = ./.;

            cargoLock = {
              lockFile = ./Cargo.lock;
            };

            cargoBuildFlags = [ "-p" "nyd-cli" ];
            cargoTestFlags = [ "-p" "nyd-cli" ];

            preBuild = ''
              rm -rf src/web/dist
              cp -r ${nyd-web} src/web/dist
            '';

            nativeBuildInputs = [ pkgs.pkg-config ];
            buildInputs = [
              pkgs.openssl
              pkgs.libpq
              pkgs.sqlite
            ] ++ lib.optionals pkgs.stdenv.hostPlatform.isDarwin [
              pkgs.darwin.apple_sdk.frameworks.Security
              pkgs.darwin.apple_sdk.frameworks.SystemConfiguration
            ];

            PQ_LIB_DIR = "${pkgs.libpq}/lib";

            meta = with lib; {
              description = "Modern local-first task manager and sync CLI";
              homepage = "https://github.com/matthewwardrop/notyetdone";
              license = licenses.asl20;
              mainProgram = "nyd";
            };
          };

          nyd-server = pkgs.rustPlatform.buildRustPackage {
            pname = "nyd-server";
            version = "0.2.4";
            src = ./.;

            cargoLock = {
              lockFile = ./Cargo.lock;
            };

            cargoBuildFlags = [ "-p" "nyd-server" ];
            cargoTestFlags = [ "-p" "nyd-server" ];

            preBuild = ''
              rm -rf src/web/dist
              cp -r ${nyd-web} src/web/dist
            '';

            nativeBuildInputs = [ pkgs.pkg-config ];
            buildInputs = [
              pkgs.openssl
              pkgs.libpq
              pkgs.sqlite
            ] ++ lib.optionals pkgs.stdenv.hostPlatform.isDarwin [
              pkgs.darwin.apple_sdk.frameworks.Security
              pkgs.darwin.apple_sdk.frameworks.SystemConfiguration
            ];

            PQ_LIB_DIR = "${pkgs.libpq}/lib";

            meta = with lib; {
              description = "NotYetDone sync server with web UI, REST API, & WebSocket sync";
              homepage = "https://github.com/matthewwardrop/notyetdone";
              license = licenses.asl20;
              mainProgram = "nyd-server";
            };
          };

          default = self.packages.${system}.nyd;
        });

      apps = forAllSystems (system: {
        nyd = {
          type = "app";
          program = "${self.packages.${system}.nyd}/bin/nyd";
        };
        nyd-server = {
          type = "app";
          program = "${self.packages.${system}.nyd-server}/bin/nyd-server";
        };
        default = self.apps.${system}.nyd;
      });

      overlays.default = final: prev: {
        nyd = self.packages.${prev.system}.nyd;
        nyd-server = self.packages.${prev.system}.nyd-server;
      };

      nixosModules = {
        nyd-server = import ./nix/modules/nyd-server.nix { inherit self; };
        default = self.nixosModules.nyd-server;
      };

      devShells = forAllSystems (system:
        let
          pkgs = pkgsFor system;
        in
        {
          default = pkgs.mkShell {
            packages = with pkgs; [
              rustc
              cargo
              rustfmt
              clippy
              rust-analyzer
              pkg-config
              openssl
              sqlite
              libpq
              postgresql
              python3
              ruff
              nodejs
              docker-compose
              podman-compose
              diesel-cli
            ];

            env = {
              RUST_SRC_PATH = "${pkgs.rustPlatform.rustLibSrc}";
              OPENSSL_DIR = "${pkgs.openssl.dev}";
              OPENSSL_LIB_DIR = "${pkgs.openssl.out}/lib";
              OPENSSL_INCLUDE_DIR = "${pkgs.openssl.dev}/include";
              PQ_LIB_DIR = "${pkgs.libpq}/lib";
              DOCKER_HOST = "unix:///run/user/1000/podman/podman.sock";
            };
          };
        });
    };
}
