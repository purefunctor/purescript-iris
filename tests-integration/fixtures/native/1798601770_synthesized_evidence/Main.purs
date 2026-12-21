module Main where

import Prelude

import Data.Reflectable (reflectType)
import Data.Symbol (reflectSymbol)
import Effect (Effect)
import Effect.Console (log)
import Prim.Boolean (True)
import Prim.Ordering (LT)
import Type.Proxy (Proxy(..))

main :: Effect Unit
main = do
  log (reflectSymbol (Proxy :: Proxy "label"))
  log (show (reflectType (Proxy :: Proxy 42)))
  log (show (reflectType (Proxy :: Proxy "text")))
  log (show (reflectType (Proxy :: Proxy True)))
  log (show (reflectType (Proxy :: Proxy LT)))
