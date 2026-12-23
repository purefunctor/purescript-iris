module Main where

import Iris.Effect (Environment, None)
import Iris.Effect.Eff (Eff)
import Safe.Coerce (coerce)

newtype Console = Console { prefix :: String }

environment :: Environment None -> Environment Console
environment = coerce

effect :: Eff Console String String -> Eff None String String
effect = coerce
