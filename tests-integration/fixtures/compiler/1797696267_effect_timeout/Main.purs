module Main where

import Prelude

import Data.Maybe (Maybe(..))
import Effect (Effect)
import Effect.Exception (message, throw)
import Iris.Effect (None)
import Iris.Effect.Eff (Eff)
import Iris.Effect.Eff as Eff
import Iris.Effect.Fiber (Exit(..))
import Iris.Effect.Time as Time

type Report = String -> Effect Unit

deadline :: Int -> Eff None String String -> Report -> Effect Unit
deadline milliseconds action report = void $ Eff.run (Time.timeout milliseconds action) case _ of
  Succeeded Nothing -> report "expired"
  Succeeded (Just value) -> report value
  Failed error -> report ("failed: " <> error)
  Died defect -> report ("died: " <> message defect)
  Cancelled -> report "cancelled"

expires :: Report -> Effect Unit
expires report = deadline 0 work report
  where
  work = Eff.finally (Time.sleep 0 *> Eff.liftEffect (report "cleanup")) do
    Eff.async \_ -> pure (Eff.liftEffect (report "cancel"))

finishes :: Report -> Effect Unit
finishes report = deadline 60000 ("early" <$ Eff.liftEffect (report "setup")) report

fails :: Report -> Effect Unit
fails = deadline 60000 (Eff.fail "early")

cancelled :: Report -> Effect Unit
cancelled = deadline 60000 (Eff.fromExit Cancelled)

defect :: Report -> Effect Unit
defect = deadline 60000 (Eff.liftEffect (throw "broken"))
