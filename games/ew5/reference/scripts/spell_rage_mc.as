package
{
   import Game.System.GameObject.Spell.SpellRage;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol4758")]
   public dynamic class spell_rage_mc extends SpellRage
   {
      
      public function spell_rage_mc()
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

