package
{
   import Game.System.GameObject.Spell.SpellRegen;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol4801")]
   public dynamic class spell_regen_mc extends SpellRegen
   {
      
      public function spell_regen_mc()
      {
         super();
         addFrameScript(60,this.frame61);
      }
      
      internal function frame61() : *
      {
         stop();
      }
   }
}

