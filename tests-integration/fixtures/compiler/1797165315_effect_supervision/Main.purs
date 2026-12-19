module Main
  ( nestedSupervision
  , killDetached
  , forkDuringCleanup
  , scopedSucceeded
  , scopedFailed
  , scopedDied
  , scopedCancelled
  ) where

import Prelude

import Data.Either (Either(..))
import Data.Maybe (Maybe(..))
import Effect (Effect)
import Effect.Exception (error, throwException)
import Effect.Ref (Ref)
import Effect.Ref as Ref
import Iris.Effect.Eff (Eff, Fiber)
import Iris.Effect.Eff as Eff
import Iris.Effect.Fiber (Exit(..))
import Iris.Effect (None)

type Report = String -> Effect Unit

type Action = Eff None String Unit

worker :: Action -> Action
worker cleanup = Eff.async \_ -> pure cleanup

scoped :: Action -> Action -> Action -> Action
scoped first second body = Eff.supervise do
  _ <- Eff.fork (worker first)
  _ <- Eff.fork (Eff.fork (worker second))
  body

nested :: Action -> Action -> Action -> Action
nested outer inner between = Eff.supervise do
  _ <- Eff.fork (worker outer)
  _ <- Eff.supervise (Eff.fork (worker inner))
  between

mark :: forall error. Report -> String -> Eff None error Unit
mark report label = Eff.liftEffect (report label)

describeExit :: forall error value. Exit error value -> String
describeExit = case _ of
  Succeeded _ -> "Succeeded"
  Failed _ -> "Failed"
  Died _ -> "Died"
  Cancelled -> "Cancelled"

reportExit :: forall error value. Report -> Exit error value -> Effect Unit
reportExit report exit = report (describeExit exit)

pending :: Report -> Action
pending report = Eff.async \_ -> pure (mark report "body")

nestedSupervision :: Report -> Effect Unit
nestedSupervision report = void do
  Eff.run (nested (mark report "outer") (mark report "inner") (mark report "between")) (reportExit report)

killDetached :: Report -> Effect Unit
killDetached report = do
  detachedReference <- Ref.new Nothing
  let
    storeDetached :: Exit String (Fiber String Unit) -> Effect Unit
    storeDetached = case _ of
      Succeeded fiber -> Ref.write (Just fiber) detachedReference
      _ -> pure unit
  _ <- Eff.run (Eff.fork (pending report)) storeDetached
  report "killing detached"
  detached <- Ref.read detachedReference
  case detached of
    Just fiber -> void (Eff.run (Eff.kill fiber :: Action) (reportExit report))
    Nothing -> report "missing detached fiber"

forkDuringCleanup :: Report -> Effect Unit
forkDuringCleanup report = void do
  let
    forking :: Action
    forking = Eff.async \_ -> pure (void (Eff.fork (mark report "escaped") :: Eff None String (Fiber String Unit)))
  Eff.run (Eff.supervise (void (Eff.fork forking :: Eff None String (Fiber String Unit)))) (reportExit report)

cleanupAwaitingRelease :: Report -> Ref (Maybe (Effect Unit)) -> Action
cleanupAwaitingRelease report releaseReference = Eff.async \done -> do
  Ref.write (Just (done (Right unit))) releaseReference
  pure (mark report "interrupted cleanup")

release :: Report -> String -> Ref (Maybe (Effect Unit)) -> Effect Unit
release report label releaseReference = do
  report ("releasing " <> label)
  stored <- Ref.read releaseReference
  case stored of
    Just releaseEffect -> releaseEffect
    Nothing -> report ("missing release for " <> label)

registered :: String -> Ref (Maybe (Effect Unit)) -> Effect (Array String)
registered label releaseReference = do
  stored <- Ref.read releaseReference
  pure case stored of
    Just _ -> [ label ]
    Nothing -> []

scopedScenario :: Report -> Boolean -> Action -> Effect Unit
scopedScenario report killParent body = do
  childRelease <- Ref.new Nothing
  grandchildRelease <- Ref.new Nothing
  let
    program = scoped
      (cleanupAwaitingRelease report childRelease)
      (cleanupAwaitingRelease report grandchildRelease)
      body
  parent <- Eff.run program (reportExit report)
  when killParent do
    void (Eff.run (Eff.kill parent :: Action) (reportExit report))
  childLabels <- registered "child" childRelease
  grandchildLabels <- registered "grandchild" grandchildRelease
  report ("registered " <> show (childLabels <> grandchildLabels))
  release report "child" childRelease
  release report "grandchild" grandchildRelease

scopedSucceeded :: Report -> Effect Unit
scopedSucceeded report = scopedScenario report false (mark report "body")

scopedFailed :: Report -> Effect Unit
scopedFailed report = scopedScenario report false (Eff.fail "error")

scopedDied :: Report -> Effect Unit
scopedDied report = scopedScenario report false (Eff.liftEffect (throwException (error "broken")))

scopedCancelled :: Report -> Effect Unit
scopedCancelled report = scopedScenario report true (pending report)
