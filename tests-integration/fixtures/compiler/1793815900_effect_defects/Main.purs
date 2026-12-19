module Main
  ( run
  , launchDefect
  , superviseChildDefect
  , observeLaunchedDefect
  , killWithThrowingCanceler
  , liftEffectDefect
  , serviceStartupDefect
  , forkServiceStartupDefect
  , finallyServiceStartupDefect
  , callbackDefects
  ) where

import Prelude

import Data.Either (Either(..))
import Effect (Effect)
import Effect.Exception (message, try)
import Effect.Exception.Unsafe (unsafeThrow)
import Effect.Ref as Ref
import Iris.Effect.Eff (Eff)
import Iris.Effect.Eff as Eff
import Iris.Effect.Fiber (Exit(..))
import Iris.Effect (Environment, None)

type Report = String -> Effect Unit

newtype Startup = Startup Int

foreign import boom :: String -> Effect Unit

foreign import throwNull :: Effect Unit

foreign import throwHostile :: Effect Unit

foreign import setTimeout :: Int -> Effect Unit -> Effect Int

foreign import clearTimeout :: Int -> Effect Unit

foreign import startupEnvironment :: Environment Startup

delay :: Int -> Eff None String Unit
delay milliseconds = Eff.async \callback -> do
  identifier <- setTimeout milliseconds (callback (Right unit))
  pure (Eff.liftEffect (clearTimeout identifier))

die :: forall services. String -> Eff services String Unit
die defect = Eff.liftEffect (boom defect)

describe :: forall value. Exit String value -> String
describe = case _ of
  Succeeded _ -> "succeeded"
  Failed error -> "failed " <> error
  Cancelled -> "cancelled"
  Died defect -> "died " <> message defect

describeAwaited :: forall value. Exit String (Exit String value) -> String
describeAwaited = case _ of
  Succeeded exit -> "awaited " <> describe exit
  exit -> describe exit

ignoreExit :: forall value. Exit String value -> Effect Unit
ignoreExit _ = pure unit

reportUncaught :: Report -> String -> Effect Unit
reportUncaught report error = report ("uncaught " <> error)

outcome :: forall value. Report -> String -> Eff None String value -> Eff None String Unit
outcome report label program = do
  fiber <- Eff.fork program
  exit <- Eff.await fiber
  Eff.liftEffect (report (label <> ": " <> describe exit))

program :: Report -> Eff None String Unit
program report = do
  dying <- Eff.fork (Eff.finally (say "released") (die "boom"))
  other <- Eff.fork (delay 10 *> say "sibling completed")
  outcome report "await" (Eff.join dying)
  _ <- Eff.await other
  outcome report "attempt" (Eff.attempt (Eff.join dying))
  outcome report "cleanup over typed" (Eff.finally (die "cleanup") (Eff.fail "typed"))
  outcome report "body over cleanup" (Eff.finally (die "cleanup") (die "body"))
  killed <- Eff.fork (Eff.finally (die "finalizer") (delay 1000))
  Eff.kill killed
  killedExit <- Eff.await killed
  say ("kill with failing finalizer: " <> describe killedExit)
  outcome report "null" (Eff.liftEffect throwNull)
  outcome report "hostile" (Eff.liftEffect throwHostile)
  say "parent continues"
  where
  say text = Eff.liftEffect (report text)

run :: Report -> Effect Unit
run report = void do
  Eff.launch { onUncaught: reportUncaught report } (program report)

launchDefect :: Report -> Effect Unit
launchDefect report = void do
  Eff.launch { onUncaught: reportUncaught report } (die "root")

superviseChildDefect :: Effect Unit
superviseChildDefect = void do
  Eff.run (Eff.supervise (Eff.fork (die "child"))) ignoreExit

observeLaunchedDefect :: Report -> Effect Unit
observeLaunchedDefect report = do
  observedRoot <- Eff.launch { onUncaught: reportUncaught report } (die "observed")
  void (Eff.run (Eff.await observedRoot) ignoreExit)

throwingCanceler :: Eff None String Unit
throwingCanceler = Eff.async \_ -> pure (die "canceler")

killWithThrowingCanceler :: Report -> Effect Unit
killWithThrowingCanceler report = do
  target <- Eff.launch { onUncaught: reportUncaught report } throwingCanceler
  void (Eff.run (Eff.kill target) ignoreExit)

liftEffectDefect :: Report -> Effect Unit
liftEffectDefect report = void do
  Eff.run (die "action") (report <<< describe)

serviceStartupDefect :: Report -> Effect Unit
serviceStartupDefect report = void do
  Eff.run (Eff.provide startupEnvironment (Eff.service @Startup)) (report <<< describe)

forkServiceStartupDefect :: Report -> Effect Unit
forkServiceStartupDefect report = void do
  Eff.run (Eff.provide startupEnvironment (Eff.fork (Eff.service @Startup))) \parent -> do
    report ("parent " <> describe parent)
    case parent of
      Succeeded child -> void do
        Eff.run (Eff.await child) (report <<< append "child " <<< describeAwaited)
      _ -> pure unit

finallyServiceStartupDefect :: Report -> Effect Unit
finallyServiceStartupDefect report = void do
  let release = void (Eff.service @Startup)
  Eff.run (Eff.provide startupEnvironment (Eff.finally release (die "body"))) (report <<< describe)

resumeAfterCallback :: Report -> String -> (Exit String Int -> Effect Unit) -> Effect Unit
resumeAfterCallback report label callback = do
  resumeReference <- Ref.new (pure unit)
  let
    pending = Eff.async \resume -> do
      Ref.write (resume (Right 42)) resumeReference
      pure (pure unit)
  fiber <- Eff.run pending callback
  _ <- Eff.run (Eff.await fiber) \exit -> report case exit of
    Succeeded (Succeeded value) -> label <> ": awaited succeeded " <> show value
    _ -> label <> ": " <> describeAwaited exit
  resume <- Ref.read resumeReference
  escaped <- try resume
  case escaped of
    Left _ -> report (label <> " escaped")
    Right _ -> pure unit

callbackDefects :: Report -> Effect Unit
callbackDefects report = do
  resumeAfterCallback report "construct" \_ -> unsafeThrow "construct"
  resumeAfterCallback report "execute" \_ -> boom "execute"
