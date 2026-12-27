module Main where

import Prelude

import Data.Foldable (sum)
import Data.Lazy (Lazy, defer, force)
import Effect (Effect)
import Effect.Console (log, logShow)
import Effect.Ref as Ref
import Effect.Unsafe (unsafePerformEffect)

main :: Effect Unit
main = do
  flag <- Ref.new false
  self <- Ref.new ([] :: Array (Lazy Int))
  let
    lazy = defer \_ -> unsafePerformEffect do
      done <- Ref.read flag
      if done then pure 1
      else do
        Ref.write true flag
        others <- Ref.read self
        pure (sum (map force others) + 1)
  Ref.write [ lazy ] self
  seed <- Ref.new 7
  x <- Ref.read seed
  logShow [ x, x + 1 ]
  logShow (force lazy)
  a <- Ref.new [ x + 10, x + 11 ]
  b <- Ref.new [ x + 20, x + 21 ]
  c <- Ref.new [ x + 30, x + 31 ]
  d <- Ref.new [ x + 40, x + 41 ]
  Ref.read a >>= logShow
  Ref.read b >>= logShow
  Ref.read c >>= logShow
  Ref.read d >>= logShow
  log "done"
