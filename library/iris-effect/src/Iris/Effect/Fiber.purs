module Iris.Effect.Fiber
  ( Step(..)
  , Opaque
  , BracketConditions
  , Canceler
  , Runtime
  , newRuntime
  , Exit(..)
  , Fiber
  , makeFiber
  , launchFiber
  , watchFiber
  , joinFiber
  , killFiber
  , bindStep
  , catchStep
  , bracketStep
  , mapStep
  , forkStep
  , killStep
  , deferStep
  ) where

import Prelude

import Data.Either (Either(..))
import Data.List (List(..))
import Data.List as List
import Data.Map (Map)
import Data.Map as Map
import Data.Maybe (Maybe(..))
import Effect (Effect, untilE)
import Effect.Exception (Error, throwException)
import Effect.Ref (Ref)
import Effect.Ref as Ref
import Effect.Uncurried (EffectFn3, runEffectFn3)
import Unsafe.Coerce (unsafeCoerce)

data Step error value
  = Pure value
  | Throw error
  | Cancel
  | Supervise (Step error value)
  | Sync (Effect value)
  | Fallible (Effect (Either error value))
  | Run (Effect (Step error value))
  | Async (Runtime -> (Either error value -> Effect Unit) -> Effect (Canceler error))
  | Bind (Step error Opaque) (Opaque -> Step error value)
  | Catch (Step Opaque value) (Opaque -> Step error value)
  | Bracket (Step error Opaque) (BracketConditions error Opaque value) (Opaque -> Step error value)
  | Fork (Step Opaque Opaque) (Fiber Opaque Opaque -> value)

type BracketConditions error resource result =
  { killed :: resource -> Step error Unit
  , failed :: error -> resource -> Step error Unit
  , died :: Error -> resource -> Step error Unit
  , completed :: result -> resource -> Step error Unit
  }

data Exit error value = Succeeded value | Failed error | Cancelled | Died Error

type Canceler error = Step error Unit

data Opaque

toOpaque :: forall value. value -> Opaque
toOpaque = unsafeCoerce

opaqueStep :: forall error value. Step error value -> Step Opaque Opaque
opaqueStep = unsafeCoerce

bindStep :: forall error a b. Step error a -> (a -> Step error b) -> Step error b
bindStep step continuation = Bind (unsafeCoerce step) (unsafeCoerce continuation)

catchStep ::
  forall inner error value. Step inner value -> (inner -> Step error value) -> Step error value
catchStep step handler = Catch (unsafeCoerce step) (unsafeCoerce handler)

bracketStep ::
  forall error resource value.
  Step error resource ->
  BracketConditions error resource value ->
  (resource -> Step error value) ->
  Step error value
bracketStep acquire conditions use =
  Bracket (unsafeCoerce acquire) (unsafeCoerce conditions) (unsafeCoerce use)

mapStep :: forall error a b. (a -> b) -> Step error a -> Step error b
mapStep function step = case step of
  Pure value -> Pure (function value)
  _ -> bindStep step (Pure <<< function)

forkStep ::
  forall error other value forked.
  Step error forked -> (Fiber error forked -> value) -> Step other value
forkStep child continuation = Fork (unsafeCoerce child) (unsafeCoerce continuation)

killStep :: forall error other value. Fiber error value -> Step other Unit
killStep fiber = Async \(Runtime runtime) callback -> do
  cancel <- interruptFiber (prioritize runtime.scheduler) fiber (callback (Right unit))
  pure (Sync cancel)

deferStep :: forall error value. (Unit -> Step error value) -> Step error value
deferStep thunk = Run (map thunk (pure unit))

foreign import tryHost :: forall result. EffectFn3 (Error -> result) result (Effect Unit) result

foreign import nextTurn :: Effect Unit -> Effect Unit

tryEffect :: Effect Unit -> Effect (Maybe Error)
tryEffect effect = runEffectFn3 tryHost Just Nothing effect

type Continuation = Opaque -> Step Opaque Opaque

data Attempt
  = AttemptCatch (Opaque -> Step Opaque Opaque)
  | AttemptResume (List Continuation)
  | AttemptBracket (BracketConditions Opaque Opaque Opaque) (Opaque -> Step Opaque Opaque)
  | AttemptRelease (BracketConditions Opaque Opaque Opaque) Opaque
  | AttemptScope Supervisor (Maybe Supervisor)
  | AttemptFinalizer (Step Opaque Opaque)
  | AttemptFinalized (Exit Opaque Opaque)

data Status
  = Suspended
  | Running
  | Runnable
  | Registering
  | Pending (Canceler Opaque)
  | Return
  | Completed

type Join = Exit Opaque Opaque -> Effect Unit

type JoinEntry = { identifier :: Int, join :: Join }

type Supervisor =
  { children :: Ref (Map Int (Effect Unit))
  , next :: Ref Int
  , closing :: Ref (Maybe (Effect Unit))
  }

type Scheduler =
  { front :: Ref (List (Effect Unit))
  , back :: Ref (List (Effect Unit))
  , draining :: Ref Boolean
  }

newtype Runtime = Runtime { scheduler :: Scheduler }

newRuntime :: Effect Runtime
newRuntime = do
  front <- Ref.new Nil
  back <- Ref.new Nil
  draining <- Ref.new false
  pure (Runtime { scheduler: { front, back, draining } })

enqueue :: Scheduler -> Effect Unit -> Effect Unit
enqueue scheduler thunk = do
  back <- Ref.read scheduler.back
  Ref.write (Cons thunk back) scheduler.back
  drainUnlessDraining scheduler

prioritize :: Scheduler -> Effect Unit -> Effect Unit
prioritize scheduler thunk = do
  front <- Ref.read scheduler.front
  Ref.write (Cons thunk front) scheduler.front

drainUnlessDraining :: Scheduler -> Effect Unit
drainUnlessDraining scheduler = do
  draining <- Ref.read scheduler.draining
  unless draining (drain scheduler)

drain :: Scheduler -> Effect Unit
drain scheduler = do
  Ref.write true scheduler.draining
  untilE do
    front <- Ref.read scheduler.front
    case front of
      Cons thunk rest -> do
        Ref.write rest scheduler.front
        thunk
        pure false
      Nil -> do
        back <- Ref.read scheduler.back
        case back of
          Nil -> pure true
          _ -> do
            Ref.write Nil scheduler.back
            Ref.write (List.reverse back) scheduler.front
            pure false
  Ref.write false scheduler.draining

newtype Fiber error value =
  Fiber
    { runtime :: Runtime
    , status :: Ref Status
    , runnableResult :: Ref (Either Opaque Opaque)
    , exit :: Ref (Exit Opaque Opaque)
    , current :: Ref (Step Opaque Opaque)
    , interrupt :: Ref Boolean
    , observed :: Ref Boolean
    , supervisor :: Ref (Maybe Supervisor)
    , continuations :: Ref (List Continuation)
    , attempts :: Ref (List Attempt)
    , bracketCount :: Ref Int
    , joins :: Ref (List JoinEntry)
    , joinIdentifier :: Ref Int
    , runTick :: Ref Int
    }

noResult :: Either Opaque Opaque
noResult = Right (toOpaque unit)

noExit :: Exit Opaque Opaque
noExit = Succeeded (toOpaque unit)

noStep :: Step Opaque Opaque
noStep = Pure (toOpaque unit)

makeFiber :: forall error value. Runtime -> Step error value -> Effect (Fiber error value)
makeFiber runtime step = do
  status <- Ref.new Suspended
  runnableResult <- Ref.new noResult
  exit <- Ref.new noExit
  current <- Ref.new (opaqueStep step)
  interrupt <- Ref.new false
  observed <- Ref.new false
  supervisor <- Ref.new Nothing
  continuations <- Ref.new Nil
  attempts <- Ref.new Nil
  bracketCount <- Ref.new 0
  joins <- Ref.new Nil
  joinIdentifier <- Ref.new 0
  runTick <- Ref.new 0
  pure
    ( Fiber
        { runtime
        , status
        , runnableResult
        , exit
        , current
        , interrupt
        , observed
        , supervisor
        , continuations
        , attempts
        , bracketCount
        , joins
        , joinIdentifier
        , runTick
        }
    )

schedule :: forall error value. Fiber error value -> Effect Unit
schedule (Fiber fiber) = do
  let
    Runtime runtime = fiber.runtime
  prioritize runtime.scheduler (run (Fiber fiber))
  drainUnlessDraining runtime.scheduler

launchFiber :: forall error value. Fiber error value -> (error -> Effect Unit) -> Effect Unit
launchFiber fiber onUncaught = do
  _ <- onComplete fiber case _ of
    Failed error -> onUncaught (unsafeCoerce error)
    _ -> pure unit
  schedule fiber

joinFiber ::
  forall error value. Fiber error value -> (Exit error value -> Effect Unit) -> Effect (Effect Unit)
joinFiber fiber callback = watchFiber fiber (\consume -> consume >>= callback)

watchFiber ::
  forall error value.
  Fiber error value -> (Effect (Exit error value) -> Effect Unit) -> Effect (Effect Unit)
watchFiber (Fiber fiber) callback = do
  canceler <- onComplete (Fiber fiber) \exit -> callback do
    Ref.write true fiber.observed
    pure (unsafeCoerce exit)
  status <- Ref.read fiber.status
  case status of
    Suspended -> schedule (Fiber fiber)
    _ -> pure unit
  pure canceler

killFiber :: forall error value. Fiber error value -> Effect Unit -> Effect (Effect Unit)
killFiber = interruptFiber identity

interruptFiber ::
  forall error value.
  (Effect Unit -> Effect Unit) -> Fiber error value -> Effect Unit -> Effect (Effect Unit)
interruptFiber dispatch fiber callback = do
  canceler <- onComplete fiber \_ -> callback
  requestCancel dispatch fiber
  pure canceler

requestCancel :: forall error value. (Effect Unit -> Effect Unit) -> Fiber error value -> Effect Unit
requestCancel dispatch (Fiber fiber) = do
  status <- Ref.read fiber.status
  case status of
    Completed -> pure unit
    _ -> do
      Ref.write true fiber.interrupt
      bracketCount <- Ref.read fiber.bracketCount
      let
        abandon = do
          Ref.write Return fiber.status
          Ref.write Cancelled fiber.exit
        abandonRegistration = do
          abandon
          runTick <- Ref.read fiber.runTick
          Ref.write (runTick + 1) fiber.runTick
      when (bracketCount == 0) case status of
        Suspended -> do
          abandon
          dispatch (schedule (Fiber fiber))
        Registering -> abandonRegistration
        Pending pending -> do
          abandonRegistration
          pushAttempt (Fiber fiber) (AttemptFinalizer (opaqueStep pending))
          dispatch (schedule (Fiber fiber))
        Runnable -> abandon
        _ -> pure unit

notify :: Join -> Exit Opaque Opaque -> Effect Unit
notify join exit = do
  escaped <- tryEffect (pure unit >>= \_ -> join exit)
  case escaped of
    Just error -> nextTurn (throwException error)
    Nothing -> pure unit

onComplete :: forall error value. Fiber error value -> Join -> Effect (Effect Unit)
onComplete (Fiber fiber) join = do
  status <- Ref.read fiber.status
  case status of
    Completed -> do
      exit <- Ref.read fiber.exit
      notify join exit
      pure (pure unit)
    _ -> do
      identifier <- Ref.read fiber.joinIdentifier
      Ref.write (identifier + 1) fiber.joinIdentifier
      joins <- Ref.read fiber.joins
      Ref.write (Cons { identifier, join } joins) fiber.joins
      pure do
        remaining <- Ref.read fiber.joins
        Ref.write (List.filter (\entry -> entry.identifier /= identifier) remaining) fiber.joins

pushAttempt :: forall error value. Fiber error value -> Attempt -> Effect Unit
pushAttempt (Fiber fiber) attempt = do
  attempts <- Ref.read fiber.attempts
  Ref.write (Cons attempt attempts) fiber.attempts

enterFinalizer :: forall error value. Fiber error value -> Effect Unit
enterFinalizer (Fiber fiber) = do
  exit <- Ref.read fiber.exit
  pushAttempt (Fiber fiber) (AttemptFinalized exit)
  bracketCount <- Ref.read fiber.bracketCount
  Ref.write (bracketCount + 1) fiber.bracketCount

die :: forall error value. Fiber error value -> Error -> Effect Unit
die (Fiber fiber) error = do
  Ref.write (Died error) fiber.exit
  Ref.write Return fiber.status

suspendContinuations :: forall error value. Fiber error value -> Effect Unit
suspendContinuations (Fiber fiber) = do
  continuations <- Ref.read fiber.continuations
  case continuations of
    Nil -> pure unit
    _ -> pushAttempt (Fiber fiber) (AttemptResume continuations)
  Ref.write Nil fiber.continuations

run :: forall error value. Fiber error value -> Effect Unit
run (Fiber fiber) = do
  initial <- Ref.read fiber.status
  untilE do
    escaped <- tryEffect (runFromStatus (Fiber fiber))
    case escaped of
      Just defect -> do
        die (Fiber fiber) defect
        runTick <- Ref.read fiber.runTick
        Ref.write (runTick + 1) fiber.runTick
        pure false
      Nothing -> pure true
  status <- Ref.read fiber.status
  case initial, status of
    Completed, _ -> pure unit
    _, Completed -> do
      exit <- Ref.read fiber.exit
      complete (Fiber fiber) exit
    _, _ -> pure unit

runFromStatus :: forall error value. Fiber error value -> Effect Unit
runFromStatus (Fiber fiber) = do
  status <- Ref.read fiber.status
  case status of
    Suspended -> do
      Ref.write Running fiber.status
      runSteps (Fiber fiber)
    Runnable -> do
      Ref.write Running fiber.status
      result <- Ref.read fiber.runnableResult
      Ref.write noResult fiber.runnableResult
      stop <- deliver (Fiber fiber) result
      unless stop (runSteps (Fiber fiber))
    Return -> do
      Ref.write Running fiber.status
      stop <- returnStep (Fiber fiber)
      unless stop (runSteps (Fiber fiber))
    Running -> pure unit
    Registering -> pure unit
    Pending _ -> pure unit
    Completed -> pure unit

deliver :: forall error value. Fiber error value -> Either Opaque Opaque -> Effect Boolean
deliver (Fiber fiber) result = case result of
  Left error -> failWith (Fiber fiber) error
  Right value -> succeedWith (Fiber fiber) value

succeedWith :: forall error value. Fiber error value -> Opaque -> Effect Boolean
succeedWith (Fiber fiber) value = do
  continuations <- Ref.read fiber.continuations
  case continuations of
    Cons continuation rest -> do
      Ref.write rest fiber.continuations
      Ref.write (continuation value) fiber.current
      pure false
    Nil -> do
      Ref.write (Succeeded value) fiber.exit
      returnStep (Fiber fiber)

failWith :: forall error value. Fiber error value -> Opaque -> Effect Boolean
failWith (Fiber fiber) error = do
  Ref.write (Failed error) fiber.exit
  returnStep (Fiber fiber)

continueWith :: forall error value. Fiber error value -> Step Opaque Opaque -> Effect Boolean
continueWith (Fiber fiber) step = do
  Ref.write step fiber.current
  pure false

pushContinuation :: forall error value. Fiber error value -> Continuation -> Effect Unit
pushContinuation (Fiber fiber) continuation = do
  continuations <- Ref.read fiber.continuations
  Ref.write (Cons continuation continuations) fiber.continuations

runSteps :: forall error value. Fiber error value -> Effect Unit
runSteps (Fiber fiber) = untilE do
  step <- Ref.read fiber.current
  case step of
    Bind inner continuation -> case inner of
      Pure value -> continueWith (Fiber fiber) (continuation value)
      Sync effect -> do
        value <- effect
        continueWith (Fiber fiber) (continuation value)
      Fallible effect -> do
        result <- effect
        case result of
          Left error -> failWith (Fiber fiber) error
          Right value -> continueWith (Fiber fiber) (continuation value)
      Throw error -> failWith (Fiber fiber) error
      Run effect -> do
        next <- effect
        case next of
          Pure value -> continueWith (Fiber fiber) (continuation value)
          Sync nextEffect -> do
            value <- nextEffect
            continueWith (Fiber fiber) (continuation value)
          Fallible nextEffect -> do
            result <- nextEffect
            case result of
              Left error -> failWith (Fiber fiber) error
              Right value -> continueWith (Fiber fiber) (continuation value)
          Throw error -> failWith (Fiber fiber) error
          _ -> do
            pushContinuation (Fiber fiber) continuation
            continueWith (Fiber fiber) next
      _ -> do
        pushContinuation (Fiber fiber) continuation
        continueWith (Fiber fiber) inner
    Pure value -> succeedWith (Fiber fiber) value
    Sync effect -> do
      value <- effect
      succeedWith (Fiber fiber) value
    Fallible effect -> do
      result <- effect
      case result of
        Left error -> failWith (Fiber fiber) error
        Right value -> succeedWith (Fiber fiber) value
    Throw error -> failWith (Fiber fiber) error
    Cancel -> do
      Ref.write Cancelled fiber.exit
      returnStep (Fiber fiber)
    Run effect -> do
      next <- effect
      continueWith (Fiber fiber) next
    Async register -> do
      localRunTick <- Ref.read fiber.runTick
      Ref.write Registering fiber.status
      let
        Runtime runtime = fiber.runtime
      canceler <- register fiber.runtime \result -> do
        tick <- Ref.read fiber.runTick
        when (tick == localRunTick) do
          Ref.write (tick + 1) fiber.runTick
          enqueue runtime.scheduler do
            resumeTick <- Ref.read fiber.runTick
            when (resumeTick == localRunTick + 1) do
              Ref.write result fiber.runnableResult
              Ref.write Runnable fiber.status
              run (Fiber fiber)
      status <- Ref.read fiber.status
      tick <- Ref.read fiber.runTick
      interrupt <- Ref.read fiber.interrupt
      bracketCount <- Ref.read fiber.bracketCount
      let
        cancelled = case status of
          Return -> true
          _ -> interrupt && bracketCount == 0 && tick == localRunTick
      if cancelled then do
        Ref.write (tick + 1) fiber.runTick
        Ref.write Cancelled fiber.exit
        pushAttempt (Fiber fiber) (AttemptFinalizer (opaqueStep canceler))
        Ref.write Running fiber.status
        returnStep (Fiber fiber)
      else do
        Ref.write (Pending canceler) fiber.status
        pure true
    Catch inner handler -> do
      suspendContinuations (Fiber fiber)
      pushAttempt (Fiber fiber) (AttemptCatch handler)
      continueWith (Fiber fiber) (opaqueStep inner)
    Bracket acquire conditions use -> do
      bracketCount <- Ref.read fiber.bracketCount
      Ref.write (bracketCount + 1) fiber.bracketCount
      suspendContinuations (Fiber fiber)
      pushAttempt (Fiber fiber) (AttemptBracket conditions use)
      continueWith (Fiber fiber) acquire
    Supervise program -> do
      previous <- Ref.read fiber.supervisor
      children <- Ref.new Map.empty
      next <- Ref.new 0
      closing <- Ref.new Nothing
      let
        supervisor = { children, next, closing }
      suspendContinuations (Fiber fiber)
      pushAttempt (Fiber fiber) (AttemptScope supervisor previous)
      Ref.write (Just supervisor) fiber.supervisor
      continueWith (Fiber fiber) program
    Fork child continuation -> do
      forked <- makeFiber fiber.runtime child
      supervisor <- Ref.read fiber.supervisor
      let
        Runtime runtime = fiber.runtime
      Ref.write (Right (continuation forked)) fiber.runnableResult
      Ref.write Runnable fiber.status
      prioritize runtime.scheduler (run (Fiber fiber))
      case supervisor of
        Nothing -> schedule forked
        Just scope -> startSupervised scope forked
      pure true

startSupervised :: Supervisor -> Fiber Opaque Opaque -> Effect Unit
startSupervised scope (Fiber child) = do
  closing <- Ref.read scope.closing
  case closing of
    Just _ -> requestCancel identity (Fiber child)
    Nothing -> do
      identifier <- Ref.read scope.next
      Ref.write (identifier + 1) scope.next
      Ref.write (Just scope) child.supervisor
      Ref.modify_ (Map.insert identifier (requestCancel identity (Fiber child))) scope.children
      _ <- onComplete (Fiber child) \_ -> do
        remaining <- Ref.modify (Map.delete identifier) scope.children
        when (Map.isEmpty remaining) do
          waiting <- Ref.read scope.closing
          case waiting of
            Just done -> done
            Nothing -> pure unit
      schedule (Fiber child)

closeScope :: Supervisor -> Map Int (Effect Unit) -> Step Opaque Unit
closeScope scope children = Async \_ callback -> do
  Ref.write (Just (callback (Right unit))) scope.closing
  pending <- Ref.new (Map.values children)
  untilE do
    rest <- Ref.read pending
    case rest of
      Nil -> pure true
      Cons cancel more -> do
        Ref.write more pending
        cancel
        pure false
  pure (Pure unit)

returnStep :: forall error value. Fiber error value -> Effect Boolean
returnStep (Fiber fiber) = do
  Ref.write Nil fiber.continuations
  untilE do
    attempts <- Ref.read fiber.attempts
    interrupt <- Ref.read fiber.interrupt
    bracketCount <- Ref.read fiber.bracketCount
    outcome <- Ref.read fiber.exit
    let
      exit = case outcome of
        Died _ -> outcome
        _ | interrupt && bracketCount == 0 -> Cancelled
        _ -> outcome
    Ref.write exit fiber.exit
    case attempts of
      Nil -> do
        Ref.write noStep fiber.current
        Ref.write Nothing fiber.supervisor
        Ref.write Completed fiber.status
        pure true
      Cons attempt rest -> do
        Ref.write rest fiber.attempts
        case attempt of
          AttemptCatch handler -> case exit of
            Failed error -> do
              Ref.write (handler error) fiber.current
              pure true
            _ -> pure false
          AttemptResume continuations -> case exit, continuations of
            Succeeded value, Cons continuation others -> do
              Ref.write others fiber.continuations
              Ref.write (continuation value) fiber.current
              pure true
            _, _ -> pure false
          AttemptBracket conditions use -> do
            Ref.write (bracketCount - 1) fiber.bracketCount
            case exit of
              Succeeded resource -> do
                pushAttempt (Fiber fiber) (AttemptRelease conditions resource)
                if interrupt && bracketCount == 1 then pure false
                else do
                  Ref.write (use resource) fiber.current
                  pure true
              _ -> pure false
          AttemptRelease conditions resource -> do
            enterFinalizer (Fiber fiber)
            let
              finalizer = case exit of
                Cancelled -> conditions.killed resource
                Died error -> conditions.died error resource
                Failed error -> conditions.failed error resource
                Succeeded value -> conditions.completed value resource
            Ref.write (opaqueStep finalizer) fiber.current
            pure true
          AttemptScope scope previous -> do
            Ref.write previous fiber.supervisor
            children <- Ref.read scope.children
            if Map.isEmpty children then pure false
            else do
              enterFinalizer (Fiber fiber)
              Ref.write (opaqueStep (closeScope scope children)) fiber.current
              pure true
          AttemptFinalizer finalizer -> do
            enterFinalizer (Fiber fiber)
            Ref.write finalizer fiber.current
            pure true
          AttemptFinalized saved -> do
            Ref.write (bracketCount - 1) fiber.bracketCount
            let
              result = case saved, exit of
                Died _, _ -> saved
                _, Died _ -> exit
                _, Cancelled -> Cancelled
                Succeeded _, Failed _ -> exit
                _, _ -> saved
            Ref.write result fiber.exit
            pure false
  status <- Ref.read fiber.status
  pure case status of
    Completed -> true
    _ -> false

complete :: forall error value. Fiber error value -> Exit Opaque Opaque -> Effect Unit
complete (Fiber fiber) exit = do
  joins <- Ref.read fiber.joins
  Ref.write Nil fiber.joins
  remaining <- Ref.new (List.reverse joins)
  untilE do
    pending <- Ref.read remaining
    case pending of
      Cons entry rest -> do
        Ref.write rest remaining
        notify entry.join exit
        pure false
      Nil -> pure true
  case exit of
    Died error -> do
      observed <- Ref.read fiber.observed
      unless observed (nextTurn do
        claimed <- Ref.read fiber.observed
        unless claimed (throwException error))
    _ -> pure unit
