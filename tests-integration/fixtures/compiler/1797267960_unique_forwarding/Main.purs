module Main where

import Prelude

import Iris.Effect (class Has)
import Iris.Effect.Build (Build)
import Iris.Effect.Build as Build
import Iris.Effect.Eff (Eff)
import Iris.Effect.Eff as Eff
import Iris.Unique (Key, class Unique, unique)

configuredKey :: Key Int
configuredKey = unique

configured :: forall r e. Has Int r => Build r e Int
configured = Build.sharedKeyed configuredKey (Build.lift (Eff.service @Int))

sharer :: forall a. Unique a => { run :: Build (config :: Int) String a -> Build (config :: Int) String a }
sharer = { run: Build.shared }

cached :: { run :: Build (config :: Int) String Int -> Build (config :: Int) String Int }
cached = sharer

program :: Eff (config :: Int) String Int
program = Build.run dependencies (Eff.service @Int)
  where
  dependencies = do
    first <- cached.run configured
    second <- cached.run (pure 9)
    pure { result: first * 10 + second }
