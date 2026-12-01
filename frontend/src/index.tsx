import { faFileCode } from "@fortawesome/free-solid-svg-icons";
import { FontAwesomeIcon } from "@fortawesome/react-fontawesome";
import { Extension, type ExtensionContext } from "shared";
import ConfigurationPage from "./ConfigurationPage.tsx";
import ServerPage from "./ServerPage.tsx";

class ConfigEditorExtension extends Extension {
  public cardConfigurationPage = ConfigurationPage;
  public cardIcon = <FontAwesomeIcon icon={faFileCode} />;

  public initialize(ctx: ExtensionContext): void {
    ctx.extensionRegistry.routes.addServerRoute({
      name: "Game Config",
      path: "/game-config",
      icon: faFileCode,
      element: ServerPage,
      permission: "files.read-content",
    });
  }
}

export default new ConfigEditorExtension();
