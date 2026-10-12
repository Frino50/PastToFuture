package Game.Interface
{
   import flash.display.MovieClip;
   import flash.display.SimpleButton;
   import flash.events.Event;
   import flash.events.MouseEvent;
   import flash.net.*;
   
   public class WorldMapArea2 extends MovieClip
   {
      
      public var btn_playmore:SimpleButton;
      
      public var extra1:MovieClip;
      
      public var trial1:MovieClip;
      
      public var extra2:MovieClip;
      
      public var btn_option:SimpleButton;
      
      public var level1:MovieClip;
      
      public var level2:MovieClip;
      
      public var btn_back:SimpleButton;
      
      public var level3:MovieClip;
      
      public var btn_credit:SimpleButton;
      
      public var btn_achievement:SimpleButton;
      
      public var btn_formation:SimpleButton;
      
      private var mGF:*;
      
      private var dispCont:*;
      
      private var confirmBattle:*;
      
      private var stageID:int = 0;
      
      public function WorldMapArea2()
      {
         super();
      }
      
      public function init(param1:*) : *
      {
         this.mGF = param1;
         this.dispCont = this.mGF.contMENU;
         this.dispCont.addChild(this);
         this.cacheAsBitmap = true;
         this.x = 0;
         this.y = 0;
         this.addEventListener(Event.ENTER_FRAME,this.frameHandle,false,0,true);
         this.btn_formation.addEventListener(MouseEvent.CLICK,this.formationClick,false,0,true);
         this.btn_achievement.addEventListener(MouseEvent.CLICK,this.achievementClick,false,0,true);
         this.btn_credit.addEventListener(MouseEvent.CLICK,this.creditClick,false,0,true);
         this.btn_playmore.addEventListener(MouseEvent.CLICK,this.playmoreClick,false,0,true);
         this.btn_option.addEventListener(MouseEvent.CLICK,this.optionClick,false,0,true);
         this.btn_back.addEventListener(MouseEvent.CLICK,this.backClick,false,0,true);
         this.level1.addEventListener(MouseEvent.CLICK,this.level1Click,false,0,true);
         this.level2.addEventListener(MouseEvent.CLICK,this.level2Click,false,0,true);
         this.level3.addEventListener(MouseEvent.CLICK,this.level3Click,false,0,true);
         this.extra1.addEventListener(MouseEvent.CLICK,this.extra1Click,false,0,true);
         this.extra2.addEventListener(MouseEvent.CLICK,this.extra2Click,false,0,true);
         this.trial1.addEventListener(MouseEvent.CLICK,this.trial1Click,false,0,true);
         this.level1.buttonMode = true;
         this.level2.buttonMode = true;
         this.level3.buttonMode = true;
         this.extra1.buttonMode = true;
         this.extra2.buttonMode = true;
         this.trial1.buttonMode = true;
         this.level1.visible = false;
         this.level2.visible = false;
         this.level3.visible = false;
         this.extra1.visible = false;
         this.extra2.visible = false;
         this.trial1.visible = false;
         if(this.mGF.datMgr.stageGetValue("normal",3) >= 1)
         {
            this.level1.visible = true;
         }
         if(this.mGF.datMgr.stageGetValue("normal",4) >= 1)
         {
            this.level2.visible = true;
         }
         if(this.mGF.datMgr.stageGetValue("normal",5) >= 1)
         {
            this.level3.visible = true;
         }
         if(this.mGF.datMgr.getStageNormalClear() >= 12)
         {
            this.extra1.visible = true;
         }
         if(this.mGF.datMgr.getStageNormalClear() >= 12)
         {
            this.extra2.visible = true;
         }
         if(this.mGF.datMgr.getStageExtraClear() >= 8)
         {
            this.trial1.visible = true;
         }
         this.level1.clear.visible = false;
         this.level2.clear.visible = false;
         this.level3.clear.visible = false;
         this.extra1.clear.visible = false;
         this.extra2.clear.visible = false;
         this.trial1.clear.visible = false;
         if(this.mGF.datMgr.stageGetValue("normal",4) >= 1)
         {
            this.level1.clear.visible = true;
         }
         if(this.mGF.datMgr.stageGetValue("normal",5) >= 1)
         {
            this.level2.clear.visible = true;
         }
         if(this.mGF.datMgr.stageGetValue("normal",6) >= 1)
         {
            this.level3.clear.visible = true;
         }
         if(this.mGF.datMgr.stageGetValue("extra",3) >= 1)
         {
            this.extra1.clear.visible = true;
         }
         if(this.mGF.datMgr.stageGetValue("extra",4) >= 1)
         {
            this.extra2.clear.visible = true;
         }
         if(this.mGF.datMgr.stageGetValue("trial",2) >= 1)
         {
            this.trial1.clear.visible = true;
         }
         this.confirmBattle = new WorldMapAreaConfirm(this.mGF,"","");
      }
      
      public function destroy() : *
      {
         if(this.confirmBattle)
         {
            this.confirmBattle.destroy();
         }
         this.confirmBattle = null;
         this.removeEventListener(Event.ENTER_FRAME,this.frameHandle);
         this.level1.removeEventListener(MouseEvent.CLICK,this.level1Click);
         this.level2.removeEventListener(MouseEvent.CLICK,this.level2Click);
         this.level3.removeEventListener(MouseEvent.CLICK,this.level3Click);
         this.extra1.removeEventListener(MouseEvent.CLICK,this.extra1Click);
         this.extra2.removeEventListener(MouseEvent.CLICK,this.extra2Click);
         this.trial1.removeEventListener(MouseEvent.CLICK,this.trial1Click);
         this.btn_formation.removeEventListener(MouseEvent.CLICK,this.formationClick);
         this.btn_achievement.removeEventListener(MouseEvent.CLICK,this.achievementClick);
         this.btn_credit.removeEventListener(MouseEvent.CLICK,this.creditClick);
         this.btn_playmore.removeEventListener(MouseEvent.CLICK,this.playmoreClick);
         this.btn_option.removeEventListener(MouseEvent.CLICK,this.optionClick);
         this.btn_back.removeEventListener(MouseEvent.CLICK,this.backClick);
         this.dispCont.removeChild(this);
         this.dispCont = null;
         this.mGF = null;
         trace("destroy world ... ok !");
      }
      
      private function formationClick(param1:MouseEvent) : void
      {
         var _loc2_:* = new worldmap_formation_mc();
         _loc2_.init(this.mGF);
      }
      
      private function achievementClick(param1:MouseEvent) : void
      {
         var _loc2_:* = new worldmap_achievement_mc();
         _loc2_.init(this.mGF);
      }
      
      private function creditClick(param1:MouseEvent) : void
      {
         var _loc2_:* = new worldmap_credit_mc();
         _loc2_.init(this.mGF);
      }
      
      private function playmoreClick(param1:MouseEvent) : void
      {
         var _loc2_:URLRequest = new URLRequest(this.mGF.hostMgr._link_sponsor);
         navigateToURL(_loc2_,"_blank");
      }
      
      private function optionClick(param1:MouseEvent) : void
      {
         var _loc2_:* = new worldmap_option_mc();
         _loc2_.init(this.mGF);
      }
      
      private function backClick(param1:MouseEvent) : void
      {
         var _loc2_:* = new worldmap_mc();
         _loc2_.init(this.mGF);
         this.destroy();
      }
      
      private function frameHandle(param1:Event) : void
      {
         var _loc2_:* = undefined;
         if(this.confirmBattle.isOk())
         {
            _loc2_ = new battle_mc();
            _loc2_.init(this.mGF,this.stageID);
            this.destroy();
         }
      }
      
      private function level1Click(param1:MouseEvent) : void
      {
         this.stageID = 4;
         this.confirmBattle.showDialog();
         this.confirmBattle.setTitle("Level 4 - The Desert Greeting");
         this.confirmBattle.setDesc("The otherworldly Anubis Spawns apparently came from across the Hellsgate with other creatures and subdued the local population. Defeat them and free the once-powerful Amazon swordwarrior tribes. \nDifficulty: Easy");
         this.confirmBattle.setTarget("Annihilate the Anubis Spawns");
      }
      
      private function level2Click(param1:MouseEvent) : void
      {
         this.stageID = 5;
         this.confirmBattle.showDialog();
         this.confirmBattle.setTitle("Level 5 - Hail of Death");
         this.confirmBattle.setDesc("The second item belonged to a mighty creature from Hellsgate who tyrannized this land. Subdue the Centaurion clan who were forced to serve her with their javelins, and make them tell you her location. \nDifficulty: Medium");
         this.confirmBattle.setTarget("Slay the Centaurion Lord");
      }
      
      private function level3Click(param1:MouseEvent) : void
      {
         this.stageID = 6;
         this.confirmBattle.showDialog();
         this.confirmBattle.setTitle("Level 6 - Shade of the Missing Land");
         this.confirmBattle.setDesc("You ambushed the Lamia in a raid of a Hobbit town - just one more amongst many unfortunate. Her magical scales shall protect your ships in the voyage towards Hellsgate. Beware of her lethal trident. \nDifficulty: Medium");
         this.confirmBattle.setTarget("Slay the Desert Queen");
      }
      
      private function extra1Click(param1:MouseEvent) : void
      {
         this.stageID = 33;
         this.confirmBattle.showDialog();
         this.confirmBattle.setTitle("Extra 3 - Desert Cultists");
         this.confirmBattle.setDesc("The vicious Anubis Spawns have awoken a powerful Earth Dragon from a mysterious desert ruin and plan to rule the entire desert with it as their master. Show them who\'s the boss! \nDifficulty: Very Hard");
         this.confirmBattle.setTarget("Slay the Earth Dragon");
      }
      
      private function extra2Click(param1:MouseEvent) : void
      {
         this.stageID = 34;
         this.confirmBattle.showDialog();
         this.confirmBattle.setTitle("Extra 4 - Ancient Dwarf Warrior");
         this.confirmBattle.setDesc("The Dwarf barbarians were used to infighting between their own clans until they were united by the old, gigantic Dwarf named Redbeard. He challenged you to a fight to find out who\'s the strongest of all. \nDifficulty: Very Hard");
         this.confirmBattle.setTarget("Bring down the gigantic Redbeard");
      }
      
      private function trial1Click(param1:MouseEvent) : void
      {
         this.stageID = 52;
         this.confirmBattle.showDialog();
         this.confirmBattle.setTitle("Trial 2 - Go! Go! Power Goblins!");
         this.confirmBattle.setDesc("A group of mad goblin scientists, the Power Goblins, have been developing mischievous technology in secret and built various constructs, including a giant war machine called the Iron Fortress. \nDifficulty: Extremely Hard");
         this.confirmBattle.setTarget("Dismantle the Iron Fortress");
      }
   }
}

