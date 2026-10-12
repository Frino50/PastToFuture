package
{
   import Game.System.GameObject.Spell.SpellThunder;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol4960")]
   public dynamic class spell_thunder_mc extends SpellThunder
   {
      
      public function spell_thunder_mc()
      {
         super();
         addFrameScript(25,this.frame26);
      }
      
      internal function frame26() : *
      {
         stop();
      }
   }
}

