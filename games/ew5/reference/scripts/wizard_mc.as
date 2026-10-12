package
{
   import Game.System.GameObject.Character.Wizard;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol404")]
   public dynamic class wizard_mc extends Wizard
   {
      
      public function wizard_mc()
      {
         super();
         addFrameScript(24,this.frame25,48,this.frame49,104,this.frame105,124,this.frame125,134,this.frame135,144,this.frame145,163,this.frame164,188,this.frame189);
      }
      
      internal function frame25() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame49() : *
      {
         gotoAndPlay("move");
      }
      
      internal function frame105() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame125() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame135() : *
      {
         gotoAndPlay("hit_stun");
      }
      
      internal function frame145() : *
      {
         gotoAndPlay("fly");
      }
      
      internal function frame164() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame189() : *
      {
         stop();
      }
   }
}

