module Main where

import Iris.Effect (class Has)
import Iris.Effect.Build as Build
import Iris.Effect.Eff as Eff
import Iris.Unique (Key, class Unique, unique)

dynamic :: Int -> Key Int
dynamic _ = unique

constrained :: forall a. Unique a => Key Int
constrained = unique

capture :: Unique Int => Int -> Key Int
capture _ = unique

type Factory = Int -> Key Int

pointFree :: Factory
pointFree = capture

inferred = capture

type Share r e = Build.Build r e Int -> Build.Build r e Int

shareInt :: forall r e. Share r e
shareInt = Build.shared

configured :: forall r e. Has Int r => Build.Build r e Int
configured = Build.shared (Build.lift (Eff.service @Int))
