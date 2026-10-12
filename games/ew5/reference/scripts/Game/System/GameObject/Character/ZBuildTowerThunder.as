package Game.System.GameObject.Character
{
   import flash.display.MovieClip;
   import flash.events.Event;
   
   public class ZBuildTowerThunder extends CharacterBase
   {
      
      public var boxHit:MovieClip;
      
      public var boxBody:MovieClip;
      
      public function ZBuildTowerThunder()
      {
         super();
      }
      
      public function destroy() : *
      {
         this.removeEventListener(Event.ENTER_FRAME,this.frameHandle);
         remove();
         trace("DESTROY TOWER !!");
      }
      
      public function init(param1:*, param2:*, param3:*, param4:int = 0, param5:String = "unit", param6:String = "ally") : *
      {
         setup(this,param1,param2,param3,param4,param5,param6);
         this.addEventListener(Event.ENTER_FRAME,this.frameHandle,false,0,true);
      }
      
      private function frameHandle(param1:Event) : void
      {
         if(isPaused() == false)
         {
            if(this.currentFrame == 35)
            {
               clip.castArrow("BOMB_THUNDER",clip.x,clip.y - 175,16 + Math.random() * 8,true);
               mGF.soundMgr.playSoundEffect("se_shock",0.6);
            }
            update();
         }
         if(isEnableDestroy())
         {
            this.destroy();
         }
      }
   }
}

