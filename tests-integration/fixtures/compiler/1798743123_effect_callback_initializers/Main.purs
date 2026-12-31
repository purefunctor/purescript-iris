module Main where

import Prelude

import Data.Function.Uncurried (Fn2, mkFn2)
import Effect (Effect)
import Effect.Uncurried (EffectFn1, runEffectFn1)

foreign import run :: EffectFn1 (Fn2 Int Int Int) Int
foreign import prepare :: Int -> Fn2 Int Int Int

deferred :: Effect Int
deferred = runEffectFn1 run (mkFn2 sub)

strict :: Effect Int
strict = runEffectFn1 run (prepare 5)
