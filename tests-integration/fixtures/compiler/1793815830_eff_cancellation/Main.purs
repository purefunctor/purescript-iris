module Main
  ( run
  , runServiceCanceler
  , runThrowingObserver
  , runSelfKill
  , runFinallyDoubleKill
  ) where

import Prelude

import Data.Either (Either(..))
import Data.Foldable (for_, sequence_)
import Data.Maybe (Maybe(..))
import Effect (Effect)
import Effect.Exception (throw)
import Effect.Ref (Ref)
import Effect.Ref as Ref
import Iris.Effect.Eff (Eff)
import Iris.Effect.Eff as Eff
import Iris.Effect.Fiber (Exit(..))
import Iris.Effect (None)
import Iris.Effect.Environment as Environment

type Report = String -> Effect Unit

newtype Canceler = Canceler (Effect Unit)

foreign import setTimeout :: Int -> Effect Unit -> Effect Int

foreign import clearTimeout :: Int -> Effect Unit

say :: Report -> String -> Eff None String Unit
say report message = Eff.liftEffect (report message)

sleep :: Report -> Int -> Eff None String Unit
sleep report milliseconds = Eff.async \callback -> do
  identifier <- setTimeout milliseconds (callback (Right unit))
  pure (say report "canceler" *> Eff.liftEffect (clearTimeout identifier))

describe :: Exit String Unit -> String
describe = case _ of
  Succeeded _ -> "succeeded"
  Failed error -> "failed " <> error
  Cancelled -> "cancelled"
  Died _ -> "died"

program :: Report -> Eff None String Unit
program report = do
  sleeping <- Eff.fork (sleep report 1000 *> say report "woke")
  say report "forked"
  Eff.kill sleeping
  say report "killed"
  sleepingExit <- Eff.await sleeping
  say report ("sleeping " <> describe sleepingExit)
  finished <- Eff.fork (pure unit)
  _ <- Eff.await finished
  Eff.kill finished
  finishedExit <- Eff.await finished
  say report ("finished " <> describe finishedExit)
  sleep report 20
  say report "done"

run :: Report -> Effect Unit
run report = void do
  Eff.launch { onUncaught: \error -> report ("uncaught " <> error) } (program report)

exitTag :: forall error value. Exit error value -> String
exitTag = case _ of
  Succeeded _ -> "Succeeded"
  Failed _ -> "Failed"
  Cancelled -> "Cancelled"
  Died _ -> "Died"

serviceCanceler :: forall error. Eff Canceler error Unit
serviceCanceler = do
  Canceler cancel <- Eff.service @Canceler
  Eff.liftEffect cancel

runWithCanceler ::
  forall error value.
  Report ->
  (Exit error value -> Effect Unit) ->
  Eff Canceler error value ->
  Effect (Eff.Fiber error value)
runWithCanceler report observe program = do
  let environment = Environment.singleton (Canceler (report "cancel"))
  Eff.run (Eff.provide environment program) observe

recordExit :: forall error value. Report -> Exit error value -> Effect Unit
recordExit report = report <<< exitTag

waitForResume :: forall error. Ref (Maybe (Effect Unit)) -> Eff Canceler error Unit
waitForResume resume = Eff.async \callback -> do
  Ref.write (Just (callback (Right unit))) resume
  pure serviceCanceler

resumeWaiting :: Ref (Maybe (Effect Unit)) -> Effect Unit
resumeWaiting resume = Ref.read resume >>= sequence_

runServiceCanceler :: Report -> Effect Unit
runServiceCanceler report = do
  _ <- runWithCanceler report (recordExit report) $ Eff.async \callback -> do
    callback (Right 42)
    pure serviceCanceler
  pending <- runWithCanceler report (recordExit report) $ Eff.async \_ -> pure serviceCanceler
  report "killing"
  void (runWithCanceler report (recordExit report) (Eff.kill pending))

runThrowingObserver :: Report -> Effect Unit
runThrowingObserver report = do
  target <- runWithCanceler report (\_ -> throw "observer") $ Eff.async \_ -> pure serviceCanceler
  void (runWithCanceler report (recordExit report) (Eff.kill target))

runSelfKill :: Report -> Effect Unit
runSelfKill report = do
  resume <- Ref.new Nothing
  self <- Ref.new Nothing
  let
    killSelf = Eff.async \callback -> do
      callback (Right unit)
      fiber <- Ref.read self
      for_ fiber \target -> runWithCanceler report (recordExit report) (Eff.kill target)
      report "registered"
      pure serviceCanceler
  fiber <- runWithCanceler report (recordExit report) (waitForResume resume *> killSelf)
  Ref.write (Just fiber) self
  resumeWaiting resume

runFinallyDoubleKill :: Report -> Effect Unit
runFinallyDoubleKill report = do
  resume <- Ref.new Nothing
  guarded <- runWithCanceler report (recordExit report)
    $ Eff.finally (waitForResume resume) (Eff.async \_ -> pure serviceCanceler)
  void (runWithCanceler report (recordExit report) (Eff.kill guarded))
  void (runWithCanceler report (recordExit report) (Eff.kill guarded))
  report "resuming"
  resumeWaiting resume
