module Main where

import Prelude

import Control.Monad.ST (ST)
import Control.Monad.ST as ST
import Control.Monad.ST.Uncurried (STFn2, mkSTFn2, runSTFn2)
import Data.Array as Array
import Data.Array.ST as STArray
import Data.Either (Either(..))
import Data.Foldable (for_)
import Data.Traversable (traverse)
import Effect (Effect)
import Effect.Console (log)
import Effect.Exception (message, try)
import Effect.Exception.Unsafe (unsafeThrow)
import Effect.Uncurried (EffectFn2, mkEffectFn2, runEffectFn2)
import Unsafe.Coerce (unsafeCoerce)

grown :: Array Int
grown = Array.foldl Array.snoc [] (Array.range 1 100)

shared :: { original :: Array Int, edited :: Array Int }
shared =
  let
    original = Array.range 1 5
    edited = ST.run (STArray.withArray (STArray.poke 0 100) original)
  in
    { original, edited }

frozen :: { first :: Array Int, second :: Array Int, third :: Array Int }
frozen = ST.run do
  array <- STArray.unsafeThaw (Array.range 1 3)
  first <- STArray.freeze array
  _ <- STArray.push 4 array
  second <- STArray.unsafeFreeze array
  copy <- STArray.thaw second
  _ <- STArray.poke 0 9 copy
  third <- STArray.unsafeFreeze copy
  pure { first, second, third }

joined :: forall r. STFn2 (Array Int) (Array Int) r (Array Int)
joined = mkSTFn2 \left right -> do
  array <- STArray.thaw left
  _ <- STArray.pushAll right array
  _ <- STArray.poke 0 0 array
  STArray.unsafeFreeze array

runners :: forall r. Array (STFn2 (Array Int) (Array Int) r (Array Int) -> Array Int -> Array Int -> ST r (Array Int))
runners = [ runSTFn2 ]

aliased :: Array Int
aliased = ST.run do
  let values = Array.range 1 3
  results <- traverse (\runner -> runner joined values values) runners
  pure (Array.concat results)

measured :: EffectFn2 (Array Int) (Array Int) Int
measured = mkEffectFn2 \left right -> pure (Array.length left + Array.length right)

throwing :: EffectFn2 (Array Int) (Array Int) Int
throwing = unsafeCoerce \(left :: Array Int) -> unsafeThrow (show left) :: Array Int -> Effect Int

effectRunners :: Array (EffectFn2 (Array Int) (Array Int) Int -> Array Int -> Array Int -> Effect Int)
effectRunners = [ runEffectFn2 ]

main :: Effect Unit
main = do
  log (show (Array.length grown) <> " " <> show (Array.take 3 grown) <> " " <> show (Array.drop 97 grown))
  log (show shared.original <> " " <> show shared.edited)
  log (show frozen.first <> " " <> show frozen.second <> " " <> show frozen.third)
  log (show aliased)
  for_ effectRunners \runner -> do
    let values = Array.range 1 4
    total <- runner measured values values
    log (show total)
    result <- try (runner throwing values (Array.range 5 6))
    case result of
      Left error -> log ("thrown " <> message error)
      Right value -> log (show value)
    log (show values)
