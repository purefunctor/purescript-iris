module Main (programs) where

import Prelude

import Control.Parallel.Class (parallel, sequential)
import Iris.Effect.Build as Build
import Iris.Effect.Eff (Eff)
import Iris.Effect.Eff as Eff

type Action = Eff () String Int

programs :: Action -> (Int -> Eff () String Unit) -> (String -> Eff () String Unit) ->
  { shared :: Action, fresh :: Action, distinct :: Action }
programs open close mark =
  let
    recipe = map (\database -> { database }) (Build.resource open close)
    production name source = do
      Build.lift (mark name)
      Build.provide source (Eff.service @Int)
    application inventory = do
      database <- Build.memoize recipe
      sequential ado
        first <- parallel (production "finance" database)
        second <- parallel (inventory database)
        in { result: first * 10 + second }
    checkout inventory = Build.run (application inventory) (Eff.service @Int)
  in
    { shared: checkout (production "inventory")
    , fresh: checkout (Build.fresh <<< production "inventory")
    , distinct: checkout (\_ -> Build.memoize recipe >>= production "inventory")
    }
