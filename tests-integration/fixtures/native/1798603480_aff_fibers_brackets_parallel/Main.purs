module Main where

import Prelude

import Control.Alt ((<|>))
import Control.Monad.Error.Class (catchError, throwError, try)
import Control.Parallel (parOneOf, parTraverse, parallel, sequential)
import Data.Either (Either(..), either)
import Data.Foldable (for_)
import Data.Int (toNumber)
import Data.Time.Duration (Milliseconds(..))
import Data.Traversable (traverse)
import Effect (Effect)
import Effect.Aff (Aff, Canceler(..), bracket, delay, finally, forkAff, generalBracket, invincible, joinFiber, killFiber, launchAff_, makeAff, never, runAff_, supervise, suspendAff)
import Effect.Class (liftEffect)
import Effect.Console (log)
import Effect.Exception (error, message, throw)
import Effect.Ref as Ref

say :: String -> Aff Unit
say = liftEffect <<< log

section :: String -> Aff Unit -> Aff Unit
section name body = do
  say ("== " <> name)
  body

sleepThen :: Int -> String -> Aff String
sleepThen ms label = do
  delay (Milliseconds (toNumber ms))
  say ("woke " <> label)
  pure label

main :: Effect Unit
main = do
  runAff_ (\result -> log ("runAff_ " <> either message show result)) (pure 42)
  launchAff_ do
    section "bind and map" do
      n <- map (_ * 2) (pure 21)
      say (show n)

    section "errors" do
      caught <- try (throwError (error "boom") :: Aff Int)
      say (either message show caught)
      recovered <- catchError (throwError (error "inner")) \e -> pure ("recovered " <> message e)
      say recovered

    section "brackets" do
      r1 <- bracket (say "acquire 1" $> 1) (\_ -> say "release 1") (\x -> say "use 1" $> (x + 10))
      say ("bracket result " <> show r1)
      r2 <- try $ bracket (say "acquire 2" $> 2) (\_ -> say "release 2") (\_ -> throwError (error "use failed") :: Aff Int)
      say ("bracket 2 " <> either message show r2)
      r3 <- try $ generalBracket (pure "resource")
        { killed: \e r -> say ("killed " <> message e <> " " <> r)
        , failed: \e r -> say ("failed " <> message e <> " " <> r)
        , completed: \v r -> say ("completed " <> v <> " " <> r)
        }
        (\r -> pure (r <> "!"))
      say ("general " <> either message identity r3)
      finally (say "finally ran") (say "body ran")

    section "fibers" do
      fiber <- forkAff (sleepThen 20 "child" <#> (_ <> " done"))
      say "forked"
      joined <- joinFiber fiber
      say ("joined " <> joined)
      sleeper <- forkAff (bracket (pure unit) (\_ -> say "sleeper released") (\_ -> delay (Milliseconds 1000.0) *> say "never printed"))
      delay (Milliseconds 5.0)
      killFiber (error "stop") sleeper
      killedResult <- try (joinFiber sleeper)
      say ("killed join " <> either message (const "ok") killedResult)
      suspended <- suspendAff (say "suspended body" $> 7)
      say "before join of suspended"
      seven <- joinFiber suspended
      say (show seven)
      neverFiber <- forkAff never
      killFiber (error "never") neverFiber
      say "killed never"
      inv <- forkAff (invincible (delay (Milliseconds 10.0) *> say "invincible finished"))
      killFiber (error "try") inv
      say "after invincible kill"

    section "cancelers" do
      ref <- liftEffect (Ref.new 0)
      f <- forkAff $ makeAff \_ -> do
        Ref.write 1 ref
        pure (Canceler \e -> liftEffect (log ("canceler ran: " <> message e)))
      delay (Milliseconds 1.0)
      killFiber (error "cancel me") f
      v <- liftEffect (Ref.read ref)
      say ("ref " <> show v)

    section "parallel" do
      results <- parTraverse (\n -> sleepThen (30 - n * 10) (show n)) [ 0, 1, 2 ]
      say (show results)
      winner <- sequential (parallel (sleepThen 30 "slow") <|> parallel (sleepThen 5 "fast"))
      say ("winner " <> winner)
      oneOf <- parOneOf [ sleepThen 15 "a", sleepThen 3 "b", sleepThen 9 "c" ]
      say ("oneOf " <> oneOf)
      both <- sequential (Tuple' <$> parallel (pure 1) <*> parallel (sleepThen 2 "x"))
      say (showTuple both)
      failed <- try (sequential (parallel (delay (Milliseconds 5.0) *> throwError (error "par fail")) *> parallel (sleepThen 50 "survivor")))
      say ("par failed " <> either message identity failed)
      altFailed <- try (sequential (parallel (throwError (error "left")) <|> parallel (throwError (error "right") :: Aff Int)))
      say ("alt failed " <> either message show altFailed)

    section "supervise" do
      r <- supervise do
        _ <- forkAff (bracket (pure unit) (\_ -> say "orphan released") (\_ -> delay (Milliseconds 1000.0)))
        delay (Milliseconds 1.0)
        pure "supervised"
      say r

    section "timers" do
      fibers <- traverse (\(Tuple' ms label) -> forkAff (delay (Milliseconds ms) *> say label))
        [ Tuple' 15.0 "third", Tuple' 5.0 "first", Tuple' 10.0 "second", Tuple' 0.0 "immediate" ]
      for_ fibers joinFiber
      say "done"

data Tuple' a b = Tuple' a b

showTuple :: forall a b. Show a => Show b => Tuple' a b -> String
showTuple (Tuple' a b) = "(" <> show a <> ", " <> show b <> ")"
