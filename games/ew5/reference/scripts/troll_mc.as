package
{
   import Game.System.GameObject.Character.Troll;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol1174")]
   public dynamic class troll_mc extends Troll
   {
      
      public function troll_mc()
      {
         super();
         addFrameScript(24,this.frame25,48,this.frame49,97,this.frame98,117,this.frame118,128,this.frame129,138,this.frame139,157,this.frame158,212,this.frame213);
      }
      
      internal function frame25() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame49() : *
      {
         gotoAndPlay("move");
      }
      
      internal function frame98() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame118() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame129() : *
      {
         gotoAndPlay("hit_stun");
      }
      
      internal function frame139() : *
      {
         gotoAndPlay("fly");
      }
      
      internal function frame158() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame213() : *
      {
         stop();
      }
   }
}

