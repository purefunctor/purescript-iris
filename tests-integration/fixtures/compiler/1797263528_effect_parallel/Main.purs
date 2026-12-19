module Main
  ( concurrent
  , serial
  , resumeSerial
  , resumeConcurrent
  , failureCancelsLeft
  , failureCancelsRight
  , defectCancelsLeft
  , defectCancelsRight
  , failingCanceler
  , asyncLeftFailure
  , killPendingBranches
  ) where

import Prelude

import Control.Parallel.Class (parallel, sequential)
import Data.Either (Either(..))
import Effect (Effect)
import Effect.Exception (message, throw)
import Effect.Ref (Ref)
import Effect.Ref as Ref
import Iris.Effect (None)
import Iris.Effect.Eff (Eff, Fiber)
import Iris.Effect.Eff as Eff
import Iris.Effect.Fiber (Exit(..), killFiber)

type Action = Eff None String Unit

type Report = String -> Effect Unit

concurrent :: Action -> Action -> Action -> Action
concurrent left right use = do
  sequential ado
    _ <- parallel left
    _ <- parallel right
    in unit
  use

serial :: Action -> Action -> Action -> Action
serial left right use = do
  ado
    _ <- left
    _ <- right
    in unit
  use

mark :: Report -> String -> Action
mark report label = Eff.liftEffect (report label)

die :: String -> Action
die defect = Eff.liftEffect (throw defect)

describeExit :: forall value. Exit String value -> String
describeExit = case _ of
  Succeeded _ -> "Succeeded"
  Failed _ -> "Failed"
  Cancelled -> "Cancelled"
  Died defect -> message defect

start :: Report -> Action -> Effect (Fiber String Unit)
start report program = Eff.run program (report <<< describeExit)

pending :: Report -> Ref (Effect Unit) -> Action -> Action
pending report resumeReference cleanup = Eff.async \callback -> do
  report "waiting"
  Ref.write (callback (Right unit)) resumeReference
  pure cleanup

resumeWith :: (Action -> Action -> Action -> Action) -> Report -> Effect Unit
resumeWith combine report = do
  resumeReference <- Ref.new (pure unit)
  let waiting = pending report resumeReference (mark report "cancel")
  _ <- start report (combine waiting (mark report "ready") (mark report "use"))
  report "resume"
  join (Ref.read resumeReference)

resumeSerial :: Report -> Effect Unit
resumeSerial = resumeWith serial

resumeConcurrent :: Report -> Effect Unit
resumeConcurrent = resumeWith concurrent

waitingBeside :: Boolean -> Action -> Report -> Effect Unit
waitingBeside waitingOnLeft failure report = do
  resumeReference <- Ref.new (pure unit)
  let waiting = pending report resumeReference (mark report "cancel")
  let use = mark report "use"
  void $ start report
    if waitingOnLeft then concurrent waiting failure use else concurrent failure waiting use

failureCancelsLeft :: Report -> Effect Unit
failureCancelsLeft = waitingBeside true (Eff.fail "bad")

failureCancelsRight :: Report -> Effect Unit
failureCancelsRight = waitingBeside false (Eff.fail "bad")

defectCancelsLeft :: Report -> Effect Unit
defectCancelsLeft = waitingBeside true (die "broken")

defectCancelsRight :: Report -> Effect Unit
defectCancelsRight = waitingBeside false (die "broken")

failingCanceler :: Report -> Effect Unit
failingCanceler report = do
  resumeReference <- Ref.new (pure unit)
  let waiting = pending report resumeReference (die "cleanup")
  void $ start report (concurrent waiting (Eff.fail "bad") (mark report "use"))

asyncLeftFailure :: Report -> Effect Unit
asyncLeftFailure report = do
  failLeftReference <- Ref.new (pure unit)
  resumeReference <- Ref.new (pure unit)
  let
    left = Eff.async \callback -> do
      Ref.write (callback (Left "left")) failLeftReference
      pure (mark report "cancel left")
    waiting = pending report resumeReference (mark report "cancel")
  _ <- start report (concurrent left waiting (mark report "use"))
  report "fail left"
  join (Ref.read failLeftReference)

killPendingBranches :: Report -> Effect Unit
killPendingBranches report = do
  resumeReference <- Ref.new (pure unit)
  let first = pending report resumeReference (mark report "cancel first")
  let second = pending report resumeReference (mark report "cancel second")
  fiber <- start report (concurrent first second (mark report "use"))
  report "kill"
  void $ killFiber fiber (pure unit)
