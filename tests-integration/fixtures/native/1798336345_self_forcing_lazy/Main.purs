module Main where

import Prelude

import Data.Lazy (defer, force)
import Effect (Effect)
import Effect.Console (logShow)
import Effect.Ref as Ref
import Effect.Unsafe (unsafePerformEffect)

main :: Effect Unit
main = do
  calls <- Ref.new 0
  self <- Ref.new (defer \_ -> [])
  let
    lazy = defer \_ -> unsafePerformEffect do
      n <- Ref.modify (_ + 1) calls
      if n == 1 then do
        inner <- Ref.read self
        pure (force inner <> [ n ])
      else pure [ n ]
  Ref.write lazy self
  logShow (force lazy)
  logShow (force lazy)
  Ref.read calls >>= logShow

  ordinaryCalls <- Ref.new 0
  let ordinary = defer \_ -> unsafePerformEffect (Ref.modify (_ + 1) ordinaryCalls)
  logShow (force ordinary)
  logShow (force ordinary)
  Ref.read ordinaryCalls >>= logShow
