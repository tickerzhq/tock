import { Composition, registerRoot } from "remotion";
import Film from "./Film";
import { fps, total } from "./timing";

registerRoot(() => <Composition id="tock" component={Film} width={1920} height={1080} fps={fps} durationInFrames={Math.round(total * fps)} />);
