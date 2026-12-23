module Main where

import Prelude

import Data.Array as Array
import Data.Either (Either(..))
import Effect (Effect)
import Effect.Console (log)
import Effect.Exception (message, try)
import Random.LCG (mkSeed)
import Test.QuickCheck (quickCheck, quickCheckWithSeed, (<?>))

main :: Effect Unit
main = do
  quickCheck \(integer :: Int) -> integer + 0 == integer
  failure <- try $ quickCheckWithSeed (mkSeed 42) 50 \(array :: Array Int) ->
    Array.length array < 5 <?> show array
  case failure of
    Left error -> log (message error)
    Right _ -> log "unexpected success"
